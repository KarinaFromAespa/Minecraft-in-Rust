//! `TagParser`: vanilla 1.21.4's `StringReader`-based SNBT parser
//! (`net.minecraft.nbt.TagParser`), with its error messages.
//!
//! 1.21.4 has no packrat SNBT grammar — that arrived in 1.21.5 with
//! `SnbtGrammar` — so this file is a direct port of `TagParser`, not of the
//! grammar. The number grammar is the regex table in `TagParser.type()`:
//! the suffix patterns are case-insensitive (`1B` is a byte, `1E5f` a
//! float), there is no hex or binary and no underscores, and a double
//! without a suffix needs a dot, so `0e0` is a plain string here. A number
//! that matches a pattern but overflows its parse (say `128b`) falls back
//! to a string, as vanilla's `NumberFormatException` catch does.
use super::packrat::{Reason, State, Sugg};
use super::{CmdResult, CommandError, Reader};
use horizon_world::nbt::{Compound, Tag};

/// The deepest SNBT nesting the parser accepts. A level of nesting costs
/// one `read_value` frame, so 256 takes 256 nested compounds: far above
/// any real command value, far below a stack overflow (vanilla has no cap
/// and would overflow; the tests pin rejection instead).
const MAX_DEPTH: usize = 256;

/// `TagParser`: one value from a reader, with vanilla's errors.
pub struct TagParser<'a> {
    input: &'a str,
    cursor: usize,
    depth: usize,
}
impl<'a> TagParser<'a> {
    pub fn new(reader: &Reader<'a>) -> Self {
        Self {
            input: reader.string,
            cursor: reader.cursor,
            depth: 0,
        }
    }
    fn reader(&self) -> Reader<'a> {
        Reader {
            string: self.input,
            cursor: self.cursor,
        }
    }
    fn set(&mut self, r: &Reader) {
        self.cursor = r.cursor;
    }
    fn err(&self, key: &'static str) -> CommandError {
        CommandError::tr_at(key, &[], &self.reader())
    }
    /// `TagParser.expect`: skip whitespace, then `StringReader.expect`.
    fn expect(&mut self, c: char) -> CmdResult<()> {
        let mut r = self.reader();
        r.skip_whitespace();
        r.expect(c)?;
        self.set(&r);
        Ok(())
    }
    /// `TagParser.hasElementSeparator`: skip whitespace, consume a comma.
    fn has_element_separator(&mut self) -> bool {
        let mut r = self.reader();
        r.skip_whitespace();
        if r.can_read() && r.peek() == ',' {
            r.skip();
            self.set(&r);
            true
        } else {
            false
        }
    }
    /// `TagParser.readValue`, depth-guarded.
    pub fn read_value(&mut self) -> CmdResult<Tag> {
        if self.depth >= MAX_DEPTH {
            return Err(self.err("argument.nbt.expected.value"));
        }
        self.depth += 1;
        let result = self.read_value_inner();
        self.depth -= 1;
        result
    }
    fn read_value_inner(&mut self) -> CmdResult<Tag> {
        let mut r = self.reader();
        r.skip_whitespace();
        if !r.can_read() {
            return Err(CommandError::tr_at("argument.nbt.expected.value", &[], &r));
        }
        self.set(&r);
        match r.peek() {
            '{' => self.read_struct().map(Tag::Compound),
            '[' => self.read_list(),
            _ => self.read_typed_value(),
        }
    }
    /// `TagParser.readTypedValue`.
    fn read_typed_value(&mut self) -> CmdResult<Tag> {
        let mut r = self.reader();
        r.skip_whitespace();
        if !r.can_read() {
            return Err(CommandError::tr_at("argument.nbt.expected.value", &[], &r));
        }
        self.set(&r);
        if r.peek() == '"' || r.peek() == '\'' {
            let s = r.read_string()?;
            self.set(&r);
            return Ok(Tag::String(s.as_str().into()));
        }
        let word = r.read_unquoted_string();
        if word.is_empty() {
            return Err(self.err("argument.nbt.expected.value"));
        }
        self.set(&r);
        Ok(typed(word))
    }
    /// `TagParser.readKey`.
    fn read_key(&mut self) -> CmdResult<String> {
        let mut r = self.reader();
        r.skip_whitespace();
        if !r.can_read() {
            return Err(CommandError::tr_at("argument.nbt.expected.key", &[], &r));
        }
        let key = r.read_string()?;
        self.set(&r);
        Ok(key)
    }
    /// `TagParser.readStruct`.
    fn read_struct(&mut self) -> CmdResult<Compound> {
        self.expect('{')?;
        let mut out = Compound::new();
        loop {
            let mut r = self.reader();
            r.skip_whitespace();
            if r.can_read() && r.peek() == '}' {
                r.skip();
                self.set(&r);
                return Ok(out);
            }
            let mark = self.cursor;
            let key = self.read_key()?;
            if key.is_empty() {
                self.cursor = mark;
                return Err(self.err("argument.nbt.expected.key"));
            }
            self.expect(':')?;
            let value = self.read_value()?;
            out.insert(key.as_str().into(), value);
            if !self.has_element_separator() {
                self.expect('}')?;
                return Ok(out);
            }
            if !self.reader().can_read() {
                return Err(self.err("argument.nbt.expected.key"));
            }
        }
    }
    /// `TagParser.readList`: an array tag when the second character is a
    /// type letter followed by `;`, else a list tag.
    fn read_list(&mut self) -> CmdResult<Tag> {
        let r = self.reader();
        if r.can_read_n(3) && !is_quoted_string_start(r.peek_at(1)) && r.peek_at(2) == ';' {
            return self.read_array_tag();
        }
        self.read_list_tag()
    }
    /// `TagParser.readArrayTag`: `[B;...]`, `[L;...]`, `[I;...]`, uppercase
    /// only.
    fn read_array_tag(&mut self) -> CmdResult<Tag> {
        self.expect('[')?;
        let mark = self.cursor;
        let mut r = self.reader();
        let c = r.read();
        r.read();
        self.set(&r);
        let mut r = self.reader();
        r.skip_whitespace();
        if !r.can_read() {
            return Err(CommandError::tr_at("argument.nbt.expected.value", &[], &r));
        }
        self.set(&r);
        match c {
            'B' => self.read_array(ArrayKind::Byte),
            'L' => self.read_array(ArrayKind::Long),
            'I' => self.read_array(ArrayKind::Int),
            _ => {
                self.cursor = mark;
                let arg = c.to_string();
                Err(CommandError::tr_at(
                    "argument.nbt.array.invalid",
                    &[&arg],
                    &self.reader(),
                ))
            }
        }
    }
    /// `TagParser.readArray`: elements of one type, else
    /// `ERROR_INSERT_MIXED_ARRAY`.
    fn read_array(&mut self, kind: ArrayKind) -> CmdResult<Tag> {
        let mut bytes: Vec<u8> = Vec::new();
        let mut ints = Vec::new();
        let mut longs = Vec::new();
        loop {
            let r = self.reader();
            if !r.can_read() || r.peek() == ']' {
                break;
            }
            let mark = self.cursor;
            let value = self.read_value()?;
            let ok = match (&kind, &value) {
                (ArrayKind::Byte, Tag::Byte(b)) => {
                    bytes.push(*b as u8);
                    true
                }
                (ArrayKind::Int, Tag::Int(i)) => {
                    ints.push(*i);
                    true
                }
                (ArrayKind::Long, Tag::Long(l)) => {
                    longs.push(*l);
                    true
                }
                _ => false,
            };
            if !ok {
                self.cursor = mark;
                let got = pretty_name(&value);
                let want = pretty_name(&kind.array_tag());
                return Err(CommandError::tr_at(
                    "argument.nbt.array.mixed",
                    &[&got, &want],
                    &self.reader(),
                ));
            }
            if !self.has_element_separator() {
                break;
            }
            if !self.reader().can_read() {
                return Err(self.err("argument.nbt.expected.value"));
            }
        }
        self.expect(']')?;
        Ok(match kind {
            ArrayKind::Byte => Tag::ByteArray(bytes),
            ArrayKind::Int => Tag::IntArray(ints),
            ArrayKind::Long => Tag::LongArray(longs),
        })
    }
    /// `TagParser.readListTag`: elements of one type, else
    /// `ERROR_INSERT_MIXED_LIST`.
    fn read_list_tag(&mut self) -> CmdResult<Tag> {
        self.expect('[')?;
        let mut r = self.reader();
        r.skip_whitespace();
        if !r.can_read() {
            return Err(CommandError::tr_at("argument.nbt.expected.value", &[], &r));
        }
        self.set(&r);
        let mut items: Vec<Tag> = Vec::new();
        let mut element: Option<&'static str> = None;
        loop {
            let r = self.reader();
            if !r.can_read() || r.peek() == ']' {
                break;
            }
            let mark = self.cursor;
            let value = self.read_value()?;
            let kind = tag_kind(&value);
            match element {
                None => element = Some(kind),
                Some(first) if first == kind => {}
                Some(first) => {
                    self.cursor = mark;
                    let got = pretty_name(&value);
                    let want = pretty_name_of_kind(first);
                    return Err(CommandError::tr_at(
                        "argument.nbt.list.mixed",
                        &[&got, &want],
                        &self.reader(),
                    ));
                }
            }
            items.push(value);
            if !self.has_element_separator() {
                break;
            }
            if !self.reader().can_read() {
                return Err(self.err("argument.nbt.expected.value"));
            }
        }
        self.expect(']')?;
        Ok(Tag::List(items))
    }
}

/// The three array kinds, with their element and array tags.
enum ArrayKind {
    Byte,
    Int,
    Long,
}
impl ArrayKind {
    fn array_tag(&self) -> Tag {
        match self {
            ArrayKind::Byte => Tag::ByteArray(Vec::new()),
            ArrayKind::Int => Tag::IntArray(Vec::new()),
            ArrayKind::Long => Tag::LongArray(Vec::new()),
        }
    }
}

/// Whether a character starts a quoted string (`StringReader.isQuotedStringStart`).
fn is_quoted_string_start(c: char) -> bool {
    c == '"' || c == '\''
}

/// The optional `(?:e[-+]?[0-9]+)?` at `i`, then the end of the string.
/// The patterns are case-insensitive, so `E` counts too.
fn exp_end(b: &[u8], i: usize) -> bool {
    if i == b.len() {
        return true;
    }
    if b[i] != b'e' && b[i] != b'E' {
        return false;
    }
    let mut j = i + 1;
    if j < b.len() && (b[j] == b'-' || b[j] == b'+') {
        j += 1;
    }
    let start = j;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    j > start && j == b.len()
}

/// `[-+]?(?:0|[1-9][0-9]*)`, full match (`INT_PATTERN`, no flags).
fn is_int(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    if i >= b.len() {
        return false;
    }
    if b[i] == b'0' {
        return i + 1 == b.len();
    }
    if !(b'1'..=b'9').contains(&b[i]) {
        return false;
    }
    i += 1;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    i == b.len()
}

/// `[-+]?(?:[0-9]+[.]?|[0-9]*[.][0-9]+)(?:e[-+]?[0-9]+)?`, full match
/// (`FLOAT_PATTERN` / `DOUBLE_PATTERN` body, case-insensitive).
fn is_float(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    // `[0-9]+` then an optional dot, then the exponent or the end.
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j > i {
        let mut k = j;
        if k < b.len() && b[k] == b'.' {
            k += 1;
        }
        if exp_end(b, k) || exp_end(b, j) {
            return true;
        }
    }
    // `[0-9]*` dot `[0-9]+`, then the exponent or the end.
    let mut k = i;
    while k < b.len() && b[k].is_ascii_digit() {
        k += 1;
    }
    if k < b.len() && b[k] == b'.' {
        k += 1;
        let frac = k;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        if k > frac && exp_end(b, k) {
            return true;
        }
    }
    false
}

/// `[-+]?(?:[0-9]+[.]|[0-9]*[.][0-9]+)(?:e[-+]?[0-9]+)?`, full match
/// (`DOUBLE_PATTERN_NOSUFFIX`, case-insensitive): a dot is required, so
/// `0e0` is not a double here.
fn is_double_nosuffix(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    if j > i && j < b.len() && b[j] == b'.' && exp_end(b, j + 1) {
        return true;
    }
    let mut k = i;
    while k < b.len() && b[k].is_ascii_digit() {
        k += 1;
    }
    if k < b.len() && b[k] == b'.' {
        k += 1;
        let frac = k;
        while k < b.len() && b[k].is_ascii_digit() {
            k += 1;
        }
        if k > frac && exp_end(b, k) {
            return true;
        }
    }
    false
}

/// `FloatTag.valueOf` canonicalizes either zero sign to positive zero.
fn float_tag(v: f32) -> Tag {
    Tag::Float(if v == 0.0 { 0 } else { v.to_bits() })
}
/// `DoubleTag.valueOf` canonicalizes either zero sign to positive zero.
fn double_tag(v: f64) -> Tag {
    Tag::Double(if v == 0.0 { 0 } else { v.to_bits() })
}

/// `TagParser.type`: the regex table, in vanilla's order. A word that
/// matches a pattern but overflows its parse falls back to a string, as
/// vanilla's `NumberFormatException` catch does.
fn typed(word: &str) -> Tag {
    if word.len() >= 2 {
        let (body, suffix) = word.split_at(word.len() - 1);
        match suffix.as_bytes()[0].to_ascii_lowercase() {
            b'f' if is_float(body) => {
                if let Ok(v) = body.parse::<f32>() {
                    return float_tag(v);
                }
            }
            b'b' if is_int(body) => {
                if let Ok(v) = body.parse::<i8>() {
                    return Tag::Byte(v);
                }
            }
            b'l' if is_int(body) => {
                if let Ok(v) = body.parse::<i64>() {
                    return Tag::Long(v);
                }
            }
            b's' if is_int(body) => {
                if let Ok(v) = body.parse::<i16>() {
                    return Tag::Short(v);
                }
            }
            b'd' if is_float(body) => {
                if let Ok(v) = body.parse::<f64>() {
                    return double_tag(v);
                }
            }
            _ => {}
        }
    }
    if is_int(word) {
        if let Ok(v) = word.parse::<i32>() {
            return Tag::Int(v);
        }
    }
    if is_double_nosuffix(word) {
        if let Ok(v) = word.parse::<f64>() {
            return double_tag(v);
        }
    }
    if word.eq_ignore_ascii_case("true") {
        return Tag::Byte(1);
    }
    if word.eq_ignore_ascii_case("false") {
        return Tag::Byte(0);
    }
    Tag::String(word.into())
}

/// A tag's kind, for the mixed-list check.
fn tag_kind(tag: &Tag) -> &'static str {
    match tag {
        Tag::End => "end",
        Tag::Byte(_) => "byte",
        Tag::Short(_) => "short",
        Tag::Int(_) => "int",
        Tag::Long(_) => "long",
        Tag::Float(_) => "float",
        Tag::Double(_) => "double",
        Tag::ByteArray(_) => "byte-array",
        Tag::String(_) => "string",
        Tag::List(_) => "list",
        Tag::Compound(_) => "compound",
        Tag::IntArray(_) => "int-array",
        Tag::LongArray(_) => "long-array",
    }
}

/// `TagType.getPrettyName`: a translation key (`TAG_Byte`, ...), resolved
/// against the loaded language, falling back to the key itself.
fn pretty_name(tag: &Tag) -> String {
    pretty_name_of_kind(tag_kind(tag))
}
fn pretty_name_of_kind(kind: &str) -> String {
    let key = match kind {
        "end" => "TAG_End",
        "byte" => "TAG_Byte",
        "short" => "TAG_Short",
        "int" => "TAG_Int",
        "long" => "TAG_Long",
        "float" => "TAG_Float",
        "double" => "TAG_Double",
        "byte-array" => "TAG_Byte_Array",
        "string" => "TAG_String",
        "list" => "TAG_List",
        "compound" => "TAG_Compound",
        "int-array" => "TAG_Int_Array",
        "long-array" => "TAG_Long_Array",
        _ => unreachable!(),
    };
    horizon_client_core::lang::get(key)
}

/// `NbtTagArgument`: one value at the reader's cursor (`TagParseRule`).
pub fn parse_tag_argument(reader: &mut Reader) -> CmdResult<Tag> {
    let mut parser = TagParser::new(reader);
    let tag = parser.read_value()?;
    reader.cursor = parser.cursor;
    Ok(tag)
}
/// `NbtTagArgument` as a compound (`TagParser.parseCompoundAsArgument` in
/// 1.21.5's naming): the value must be a compound.
pub fn parse_compound_argument(reader: &mut Reader) -> CmdResult<Compound> {
    match parse_tag_argument(reader)? {
        Tag::Compound(c) => Ok(c),
        _ => Err(CommandError::tr_at(
            "argument.nbt.expected.compound",
            &[],
            reader,
        )),
    }
}
/// `TagParser.parseTag`: one value from the whole string, trailing data
/// is an error (1.21.5 named it `parseFully`).
pub fn parse_fully(text: &str) -> CmdResult<Tag> {
    let mut reader = Reader::new(text);
    let tag = parse_tag_argument(&mut reader)?;
    reader.skip_whitespace();
    if reader.can_read() {
        return Err(CommandError::tr_at("argument.nbt.trailing", &[], &reader));
    }
    Ok(tag)
}
/// Parse with an outer state (TagParseRule inside another grammar).
pub fn rule_in<V: super::packrat::Value>(
    state: &mut State<V>,
    wrap: impl Fn(Tag) -> V,
) -> Option<V> {
    let mut r = state.reader();
    r.skip_whitespace();
    state.set_reader(&r);
    let mark = state.cursor;
    let mut reader = state.reader();
    match parse_tag_argument(&mut reader) {
        Ok(t) => {
            state.set_reader(&reader);
            Some(wrap(t))
        }
        Err(e) => {
            state.store(mark, Sugg::Empty, Reason::Error(e));
            None
        }
    }
}
/// `ParserUtils.parseJson`: one STRICT JSON value at the reader's cursor
/// (1.21.4 only; 1.21.5 replaced it with the packrat SNBT grammar, so the
/// component and style arguments parse SNBT there). The reader advances past
/// the value; trailing input is left for the next argument. A JSON `null`
/// anywhere is an error: the codecs reject it and the Tag form has no null.
pub fn parse_json_argument(reader: &mut Reader) -> Result<Tag, String> {
    let rest = reader.remaining();
    let mut stream = serde_json::Deserializer::from_str(rest).into_iter::<serde_json::Value>();
    let value = match stream.next() {
        Some(Ok(v)) => v,
        Some(Err(e)) => return Err(e.to_string()),
        None => return Err("Expected a JSON value".to_owned()),
    };
    reader.cursor += stream.byte_offset();
    json_to_tag(&value)
}
/// Strict JSON-to-Tag, mirroring `horizon_client_core::scoreboard::json_to_tag`
/// except that `null` is an error instead of an empty string: vanilla's codec
/// rejects a JSON null where a component or style belongs.
fn json_to_tag(v: &serde_json::Value) -> Result<Tag, String> {
    match v {
        serde_json::Value::Null => Err("null is not a valid value".to_owned()),
        serde_json::Value::Bool(b) => Ok(Tag::Byte(i8::from(*b))),
        serde_json::Value::Number(n) => match n.as_i64() {
            Some(i) => Ok(i32::try_from(i).map_or(Tag::Long(i), Tag::Int)),
            None => Ok(Tag::Double(n.as_f64().unwrap_or(0.0).to_bits())),
        },
        serde_json::Value::String(s) => Ok(Tag::String(s.as_str().into())),
        serde_json::Value::Array(a) => {
            let mut out = Vec::with_capacity(a.len());
            for item in a {
                out.push(json_to_tag(item)?);
            }
            Ok(Tag::List(out))
        }
        serde_json::Value::Object(o) => {
            let mut out = Compound::new();
            for (k, item) in o {
                out.insert(k.as_str().into(), json_to_tag(item)?);
            }
            Ok(Tag::Compound(out))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Tag, parse_fully};

    /// A crafted over-deep value must be rejected, never overflow the stack.
    #[test]
    fn deeply_nested_compound_is_rejected_not_overflowed() {
        let mut deep = String::from("1");
        for _ in 0..400 {
            deep = format!("{{a:{deep}}}");
        }
        assert!(parse_fully(&deep).is_err());
    }

    /// The `extra` chain of a JSON text component is the same SNBT shape.
    #[test]
    fn deeply_nested_list_is_rejected_not_overflowed() {
        let mut deep = String::from("\"x\"");
        for _ in 0..400 {
            deep = format!("[{deep}]");
        }
        assert!(parse_fully(&deep).is_err());
    }

    /// Shallow, real command values must still parse (the cap is not too low).
    #[test]
    fn shallow_values_still_parse() {
        assert!(parse_fully("{a:{b:{c:1}}}").is_ok());
        assert!(parse_fully("[[1,2],[3,4]]").is_ok());
    }

    /// Deep but real values parse: 50 nested compounds, and an item whose
    /// `container` holds an item with a `container`, ten levels down.
    #[test]
    fn deep_real_values_still_parse() {
        let mut compound = String::from("1");
        for _ in 0..50 {
            compound = format!("{{a:{compound}}}");
        }
        assert!(parse_fully(&compound).is_ok());
        let mut item = String::from("{id:\"minecraft:stone\",count:1}");
        for _ in 0..10 {
            item = format!(
                "{{id:\"minecraft:shulker_box\",count:1,components:{{\"minecraft:container\":[{{slot:0,item:{item}}}]}}}}"
            );
        }
        assert!(parse_fully(&item).is_ok());
    }

    /// 1.21.4's `TagParser` takes a trailing comma in compounds, lists and
    /// arrays, and rejects a comma alone or two in a row.
    #[test]
    fn trailing_comma_rules() {
        assert!(parse_fully("{a:1b,}").is_ok());
        assert!(parse_fully("[1, 2 ,]").is_ok());
        assert!(parse_fully("[I;1,2,]").is_ok());
        assert!(parse_fully("{a:[{},],}").is_ok());
        for bad in ["{,}", "[,]", "[I;,]", "{a:1b,,}", "[1,,2]", "[1,,]"] {
            assert!(parse_fully(bad).is_err(), "{bad}");
        }
    }

    /// 1.21.4's `TagParser` has no packrat grammar: its number table is the
    /// regexes, so suffixes are case-insensitive, `0e0` is a string (a
    /// suffix-less double needs a dot), and an overflowing integer is a
    /// string, not an error.
    #[test]
    fn number_table_is_the_regexes() {
        assert_eq!(parse_fully("1B").unwrap(), Tag::Byte(1));
        assert_eq!(parse_fully("1L").unwrap(), Tag::Long(1));
        assert_eq!(parse_fully("1S").unwrap(), Tag::Short(1));
        assert_eq!(parse_fully("1.5F").unwrap(), Tag::Float(0x3fc0_0000));
        assert_eq!(
            parse_fully("1.5D").unwrap(),
            Tag::Double(0x3ff8_0000_0000_0000)
        );
        assert_eq!(
            parse_fully("1.5E3").unwrap(),
            Tag::Double(1500.0f64.to_bits())
        );
        assert_eq!(parse_fully("0e0").unwrap(), Tag::String("0e0".into()));
        assert_eq!(parse_fully("-0e0").unwrap(), Tag::String("-0e0".into()));
        assert_eq!(parse_fully("00").unwrap(), Tag::String("00".into()));
        assert_eq!(
            parse_fully("9999999999999999999999").unwrap(),
            Tag::String("9999999999999999999999".into())
        );
        assert_eq!(parse_fully("128b").unwrap(), Tag::String("128b".into()));
        assert_eq!(parse_fully("TRUE").unwrap(), Tag::Byte(1));
        assert_eq!(parse_fully("False").unwrap(), Tag::Byte(0));
    }

    /// Mixed lists and arrays are errors, with the new value's type first.
    #[test]
    fn mixed_lists_and_arrays_are_errors() {
        assert!(parse_fully("[1, \"x\"]").is_err());
        assert!(parse_fully("[B;1b, 2]").is_err());
        assert!(parse_fully("[I;1, 2l]").is_err());
        assert!(parse_fully("[X;1]").is_err());
        assert_eq!(
            parse_fully("[B;1b, 2b]").unwrap(),
            Tag::ByteArray(vec![1, 2])
        );
        assert_eq!(
            parse_fully("[L;1l, 2l]").unwrap(),
            Tag::LongArray(vec![1, 2])
        );
    }
}

#[cfg(test)]
mod floating_zero_tests {
    use super::*;
    use horizon_world::nbt::{Limits, read_network};

    fn cases() -> Vec<(&'static str, Tag)> {
        vec![
            ("0.0f", Tag::Float(0)),
            ("-0.0f", Tag::Float(0)),
            ("0e0f", Tag::Float(0)),
            ("-0e0f", Tag::Float(0)),
            ("0.0d", Tag::Double(0)),
            ("-0.0d", Tag::Double(0)),
            ("0e0d", Tag::Double(0)),
            ("-0e0d", Tag::Double(0)),
            ("0.0", Tag::Double(0)),
            ("-0.0", Tag::Double(0)),
            ("0e0", Tag::Double(0)),
            ("-0e0", Tag::Double(0)),
            ("1.25f", Tag::Float(0x3fa0_0000)),
            ("-1.25f", Tag::Float(0xbfa0_0000)),
            ("1.25d", Tag::Double(0x3ff4_0000_0000_0000)),
            ("-1.25d", Tag::Double(0xbff4_0000_0000_0000)),
            ("1e-45f", Tag::Float(1)),
            ("-1e-45f", Tag::Float(0x8000_0001)),
            ("5e-324d", Tag::Double(1)),
            ("-5e-324d", Tag::Double(0x8000_0000_0000_0001)),
            ("-0", Tag::Int(0)),
        ]
    }
    /// The command parser is 1.21.4's `TagParser`: a suffix-less double
    /// needs a dot, so `0e0` is a plain string there (the packrat grammar
    /// took it as a double, and the world parser below still does).
    fn command_cases() -> Vec<(&'static str, Tag)> {
        cases()
            .into_iter()
            .map(|(text, tag)| match text {
                "0e0" => ("0e0", Tag::String("0e0".into())),
                "-0e0" => ("-0e0", Tag::String("-0e0".into())),
                _ => (text, tag),
            })
            .collect()
    }
    #[test]
    fn command_text_keeps_tag_factory_zero_and_nonzero_bits() {
        for (text, expected) in command_cases() {
            assert_eq!(parse_fully(text).unwrap(), expected, "{text}");
        }
    }
    #[test]
    fn world_text_keeps_tag_factory_zero_and_nonzero_bits() {
        for (text, expected) in cases() {
            let (actual, used) = horizon_world::nbt::parse_snbt(text).unwrap();
            assert_eq!(used, text.len(), "{text}");
            assert_eq!(actual, expected, "{text}");
        }
    }
    #[test]
    fn binary_decode_already_canonicalizes_only_zero() {
        for (bits, expected) in [
            (0u32, 0),
            (0x8000_0000, 0),
            (1, 1),
            (0x8000_0001, 0x8000_0001),
            (0x3fa0_0000, 0x3fa0_0000),
            (0xbfa0_0000, 0xbfa0_0000),
        ] {
            let mut bytes = vec![5];
            bytes.extend(bits.to_be_bytes());
            assert_eq!(
                read_network(&bytes, Limits::default()).unwrap(),
                (Tag::Float(expected), bytes.len())
            );
        }
        for (bits, expected) in [
            (0u64, 0),
            (0x8000_0000_0000_0000, 0),
            (1, 1),
            (0x8000_0000_0000_0001, 0x8000_0000_0000_0001),
            (0x3ff4_0000_0000_0000, 0x3ff4_0000_0000_0000),
            (0xbff4_0000_0000_0000, 0xbff4_0000_0000_0000),
        ] {
            let mut bytes = vec![6];
            bytes.extend(bits.to_be_bytes());
            assert_eq!(
                read_network(&bytes, Limits::default()).unwrap(),
                (Tag::Double(expected), bytes.len())
            );
        }
    }
}
