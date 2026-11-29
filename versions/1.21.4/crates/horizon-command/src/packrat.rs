//! A port of vanilla 1.21.4's packrat parsing library (`net.minecraft.util.parsing.packrat`):
//! terms, named rules with per-position memoisation, scopes, cuts, and the
//! "longest only" error collector whose entries become both the parse error
//! and the completion suggestions.
//!
//! This is 1.21.4's model, not 1.21.5's: `Scope` is a flat map of atom values
//! — each alternative parses into a fresh scope and merges it on success,
//! each rule into a fresh scope — and `Dictionary` maps atoms straight to
//! rules, with no forward entries (`Term.named` looks the rule up at parse
//! time). `ParseState` is the abstract class with its `(atom, mark)` cache,
//! and the terminals are single characters (`TerminalCharacter`) and words
//! (`TerminalWord`). Failures store ready exceptions, never delayed ones:
//! there is no `DelayedException` in 1.21.4.
use super::{CmdResult, CommandError, Reader, SuggestionsBuilder, args};
use std::collections::HashMap;
use std::rc::Rc;

pub type Atom = &'static str;
pub type RuleId = usize;

/// A value a rule produces (an element of `Scope`).
pub trait Value: Clone {
    fn list(items: Vec<Self>) -> Self;
}

/// Why a term failed: an exception with its own cursor.
#[derive(Clone, Debug)]
pub enum Reason {
    /// An exception with its own cursor.
    Error(CommandError),
}

/// SuggestionSupplier.
#[derive(Clone, Debug)]
pub enum Sugg {
    Empty,
    Values(Rc<Vec<String>>),
    /// ResourceSuggestion: ids completed with suggestResource.
    Resources(Rc<Vec<String>>),
}

/// Scope: a flat map of atom values (`Scope.values`).
pub struct Scope<V> {
    values: HashMap<Atom, V>,
}
impl<V: Clone> Scope<V> {
    fn new() -> Self {
        Self {
            values: HashMap::new(),
        }
    }
    /// Scope.put.
    pub fn put(&mut self, atom: Atom, value: V) {
        self.values.insert(atom, value);
    }
    /// Scope.get.
    pub fn get(&self, atom: Atom) -> Option<V> {
        self.values.get(atom).cloned()
    }
    /// Scope.getAny: the first of several atoms that has a value.
    pub fn get_any(&self, atoms: &[Atom]) -> Option<V> {
        atoms.iter().find_map(|a| self.get(a))
    }
    /// Whether the atom has an entry.
    pub fn has(&self, atom: Atom) -> bool {
        self.values.contains_key(atom)
    }
    /// Scope.putAll.
    pub fn put_all(&mut self, other: &Self) {
        for (k, v) in &other.values {
            self.values.insert(k, v.clone());
        }
    }
}

/// A rule: a term with an action, or hand-written parsing.
pub enum Rule<V> {
    Term(Term<V>, Rc<dyn Fn(&mut State<V>) -> Option<V>>),
    Custom(Rc<dyn Fn(&mut State<V>) -> Option<V>>),
}

pub enum Term<V> {
    Seq(Vec<Term<V>>),
    Alt(Vec<Term<V>>),
    Opt(Box<Term<V>>),
    Marker(Atom, V),
    Cut,
    Empty,
    /// `Term.named`: parse the rule and store its value under the rule's
    /// own name (`Term$Reference`).
    Named {
        rule: RuleId,
        store: Atom,
    },
    /// StringReaderTerms.TerminalCharacter: one character.
    Char(char),
    /// StringReaderTerms.TerminalWord.
    Word(String),
}

pub fn seq<V>(t: Vec<Term<V>>) -> Term<V> {
    Term::Seq(t)
}
pub fn alt<V>(t: Vec<Term<V>>) -> Term<V> {
    Term::Alt(t)
}
pub fn opt<V>(t: Term<V>) -> Term<V> {
    Term::Opt(Box::new(t))
}
pub fn ch<V>(c: char) -> Term<V> {
    Term::Char(c)
}

/// Dictionary: named rules, looked up by atom at parse time.
pub struct Grammar<V> {
    names: Vec<Atom>,
    rules: Vec<Option<Rule<V>>>,
    pub top: RuleId,
}
impl<V: Value> Default for Grammar<V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<V: Value> Grammar<V> {
    pub fn new() -> Self {
        Self {
            names: Vec::new(),
            rules: Vec::new(),
            top: 0,
        }
    }
    /// The id of a rule name, creating its slot (`Dictionary` holds the
    /// rules by atom; a slot with no rule yet is unbound).
    pub fn id(&mut self, name: Atom) -> RuleId {
        if let Some(i) = self.names.iter().position(|n| *n == name) {
            return i;
        }
        self.names.push(name);
        self.rules.push(None);
        self.names.len() - 1
    }
    /// Dictionary.put: `putIfAbsent`, else an IllegalArgumentException.
    pub fn put(&mut self, name: Atom, rule: Rule<V>) -> RuleId {
        let id = self.id(name);
        assert!(self.rules[id].is_none(), "Trying to override rule: {name}");
        self.rules[id] = Some(rule);
        id
    }
    pub fn put_term(
        &mut self,
        name: Atom,
        term: Term<V>,
        action: impl Fn(&mut State<V>) -> Option<V> + 'static,
    ) -> RuleId {
        self.put(name, Rule::Term(term, Rc::new(action)))
    }
    pub fn put_custom(
        &mut self,
        name: Atom,
        f: impl Fn(&mut State<V>) -> Option<V> + 'static,
    ) -> RuleId {
        self.put(name, Rule::Custom(Rc::new(f)))
    }
    /// Term.named: parse the rule and store it under its own name.
    pub fn named(&mut self, name: Atom) -> Term<V> {
        let rule = self.id(name);
        Term::Named { rule, store: name }
    }

    /// Grammar.parseForCommands: parse at the reader's cursor; on failure
    /// the first error stored at the furthest position.
    pub fn parse_for_commands(&self, reader: &mut Reader) -> CmdResult<V> {
        self.parse_for_commands_with(reader, None)
    }
    /// parse_for_commands with a context value the rules can read (`State::ctx`).
    pub fn parse_for_commands_with(
        &self,
        reader: &mut Reader,
        ctx: Option<&dyn std::any::Any>,
    ) -> CmdResult<V> {
        let mut state = State::new(self, reader.string, reader.cursor);
        state.ctx = ctx;
        let result = state.parse_top();
        reader.cursor = state.cursor;
        match result {
            Some(v) => Ok(v),
            None => Err(state.first_error()),
        }
    }
    /// Grammar.parseForSuggestions.
    pub fn parse_for_suggestions(&self, builder: &mut SuggestionsBuilder) {
        self.parse_for_suggestions_with(builder, None)
    }
    pub fn parse_for_suggestions_with(
        &self,
        builder: &mut SuggestionsBuilder,
        ctx: Option<&dyn std::any::Any>,
    ) {
        let mut state = State::new(self, builder.input, builder.start);
        state.ctx = ctx;
        state.parse_top();
        if state.errors.is_empty() {
            return;
        }
        let mut offset = builder.offset(state.last_cursor.max(0) as usize);
        for (sugg, _) in &state.errors {
            match sugg {
                Sugg::Empty => {}
                Sugg::Values(v) => offset.suggest_matching(v.iter().map(String::as_str)),
                Sugg::Resources(ids) => args::suggest_resources(&mut offset, ids.iter(), ""),
            }
        }
        builder.add(offset);
    }
}

/// ParseState over a string (StringReaderParserState) with a LongestOnly
/// error collector.
pub struct State<'g, V> {
    grammar: &'g Grammar<V>,
    pub input: &'g str,
    pub cursor: usize,
    /// ParseState.ruleCache, keyed by (mark, rule) with the value and the
    /// mark after the parse (`CacheKey`/`CacheEntry`).
    cache: HashMap<(usize, RuleId), Option<(V, usize)>>,
    /// The current rule's scope (`Rule$WrappedTerm` parses its term into a
    /// fresh one).
    pub scope: Scope<V>,
    controls: Vec<bool>,
    errors: Vec<(Sugg, Reason)>,
    last_cursor: isize,
    /// Current rule-recursion depth, bounded by `MAX_DEPTH` so a crafted
    /// deeply nested value (SNBT compound/list or a JSON text component's
    /// `extra` chain) fails to parse instead of overflowing the stack.
    depth: usize,
    /// Context for the rules (e.g. the registries a lookup checks).
    pub ctx: Option<&'g dyn std::any::Any>,
}
/// The deepest rule nesting the parser accepts. A level of SNBT nesting costs
/// about four rules: 256 takes 63 nested compounds, 36 levels of a text
/// component's `extra` list, or 13 containers in an item in a container. It
/// stays under the stack overflow of a 2 MiB thread (the server thread's,
/// Rust's default) in a debug build, where frames are largest: 384 overflows.
const MAX_DEPTH: usize = 256;
const UNBOUND: usize = usize::MAX;
impl<'g, V: Value> State<'g, V> {
    pub fn new(grammar: &'g Grammar<V>, input: &'g str, cursor: usize) -> Self {
        Self {
            grammar,
            input,
            cursor,
            cache: HashMap::new(),
            scope: Scope::new(),
            controls: Vec::new(),
            errors: Vec::new(),
            last_cursor: -1,
            depth: 0,
            ctx: None,
        }
    }
    pub fn reader(&self) -> Reader<'g> {
        Reader {
            string: self.input,
            cursor: self.cursor,
        }
    }
    pub fn set_reader(&mut self, r: &Reader) {
        self.cursor = r.cursor;
    }
    fn discard_shorter(&mut self, cursor: usize) {
        if cursor as isize > self.last_cursor {
            self.last_cursor = cursor as isize;
            self.errors.clear();
        }
    }
    /// ErrorCollector.store.
    pub fn store(&mut self, cursor: usize, sugg: Sugg, reason: Reason) {
        self.discard_shorter(cursor);
        if cursor as isize == self.last_cursor {
            self.errors.push((sugg, reason));
        }
    }
    fn parse_top(&mut self) -> Option<V> {
        let r = self.parse(self.grammar.top);
        if r.is_some() {
            // ErrorCollector.finish: the parse got this far.
            self.discard_shorter(self.cursor);
        }
        r
    }
    fn first_error(&self) -> CommandError {
        if let Some((_, reason)) = self.errors.first() {
            return match reason {
                Reason::Error(e) => e.clone(),
            };
        }
        CommandError::new(horizon_client_core::text::Text::literal("Failed to parse"))
    }
    /// ParseState.parse: a named rule, memoised per position.
    pub fn parse(&mut self, rule: RuleId) -> Option<V> {
        let mark = self.cursor;
        if let Some(entry) = self.cache.get(&(mark, rule)) {
            return match entry {
                None => None,
                Some((v, after)) => {
                    let v = v.clone();
                    self.cursor = *after;
                    Some(v)
                }
            };
        }
        if self.depth >= MAX_DEPTH {
            return None;
        }
        self.depth += 1;
        let result = match self.grammar.rules[rule].as_ref() {
            Some(Rule::Term(term, action)) => {
                let action = action.clone();
                // `Rule$WrappedTerm`: the term parses into a fresh scope,
                // and the action reads that scope.
                let mut fresh = Scope::new();
                std::mem::swap(&mut self.scope, &mut fresh);
                let ok = self.term(term, UNBOUND);
                let r = if ok { action(self) } else { None };
                std::mem::swap(&mut self.scope, &mut fresh);
                r
            }
            Some(Rule::Custom(f)) => {
                let f = f.clone();
                f(self)
            }
            None => panic!("Unbound rule {}", self.grammar.names[rule]),
        };
        self.depth -= 1;
        let entry = result.clone().map(|v| (v, self.cursor));
        self.cache.insert((mark, rule), entry);
        result
    }
    fn skip_whitespace(&mut self) {
        let mut r = self.reader();
        r.skip_whitespace();
        self.cursor = r.cursor;
    }
    fn term(&mut self, term: &'g Term<V>, control: usize) -> bool {
        match term {
            Term::Seq(items) => {
                let mark = self.cursor;
                for t in items {
                    if !self.term(t, control) {
                        self.cursor = mark;
                        return false;
                    }
                }
                true
            }
            Term::Alt(items) => {
                self.controls.push(false);
                let ctl = self.controls.len() - 1;
                let mark = self.cursor;
                let mut ok = false;
                for t in items {
                    if self.controls[ctl] {
                        break;
                    }
                    // `Term$Alternative`: each branch parses into a fresh
                    // scope, merged into the parent's only on success; a
                    // failed branch restores the cursor.
                    let mut branch = Scope::new();
                    std::mem::swap(&mut self.scope, &mut branch);
                    let branch_ok = self.term(t, ctl);
                    std::mem::swap(&mut self.scope, &mut branch);
                    if branch_ok {
                        self.scope.put_all(&branch);
                        ok = true;
                        break;
                    }
                    self.cursor = mark;
                }
                self.controls.pop();
                ok
            }
            Term::Opt(t) => {
                let mark = self.cursor;
                if !self.term(t, control) {
                    self.cursor = mark;
                }
                true
            }
            Term::Marker(atom, v) => {
                self.scope.put(atom, v.clone());
                true
            }
            Term::Cut => {
                if control != UNBOUND {
                    self.controls[control] = true;
                }
                true
            }
            Term::Empty => true,
            Term::Named { rule, store } => match self.parse(*rule) {
                Some(v) => {
                    self.scope.put(store, v);
                    true
                }
                None => false,
            },
            Term::Char(c) => {
                self.skip_whitespace();
                let mark = self.cursor;
                let mut r = self.reader();
                if r.can_read() {
                    let got = r.read();
                    self.cursor = r.cursor;
                    if got == *c {
                        return true;
                    }
                }
                let text = c.to_string();
                self.store(
                    mark,
                    Sugg::Values(Rc::new(vec![text.clone()])),
                    Reason::Error(CommandError::tr_at(
                        "argument.literal.incorrect",
                        &[&text],
                        &Reader {
                            string: self.input,
                            cursor: mark,
                        },
                    )),
                );
                false
            }
            Term::Word(word) => {
                self.skip_whitespace();
                let mark = self.cursor;
                let mut r = self.reader();
                let value = r.read_unquoted_string();
                self.cursor = r.cursor;
                if value != word {
                    self.store(
                        mark,
                        Sugg::Values(Rc::new(vec![word.clone()])),
                        Reason::Error(CommandError::tr_at(
                            "argument.literal.incorrect",
                            &[word],
                            &Reader {
                                string: self.input,
                                cursor: mark,
                            },
                        )),
                    );
                    return false;
                }
                true
            }
        }
    }
}
