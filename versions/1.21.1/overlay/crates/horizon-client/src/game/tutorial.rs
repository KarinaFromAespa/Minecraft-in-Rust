//! Client tutorial progression (`net.minecraft.client.tutorial`).

/// The numeric values are the order in `options_file::TUTORIAL_STEPS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Movement = 0,
    FindTree = 1,
    PunchTree = 2,
    OpenInventory = 3,
    CraftPlanks = 4,
    None = 5,
}

impl Step {
    pub(super) fn from_option(value: i32) -> Self {
        match value {
            0 => Self::Movement,
            1 => Self::FindTree,
            2 => Self::PunchTree,
            3 => Self::OpenInventory,
            4 => Self::CraftPlanks,
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hint {
    Move,
    Look,
    FindTree,
    PunchTree,
    OpenInventory,
    CraftPlanks,
    SocialInteractions,
    /// `BundleTutorial`'s insert hint, shown when a bundle is picked up.
    BundleInsert,
}
impl Hint {
    /// The hint's name, as in its `tutorial.<name>.title` key.
    fn name(self) -> &'static str {
        match self {
            Hint::Move => "move",
            Hint::Look => "look",
            Hint::FindTree => "find_tree",
            Hint::PunchTree => "punch_tree",
            Hint::OpenInventory => "open_inventory",
            Hint::CraftPlanks => "craft_planks",
            Hint::SocialInteractions => "socialInteractions",
            Hint::BundleInsert => "bundleInsert",
        }
    }
}

/// The observations needed on the first tick of each step.
#[derive(Default)]
pub(super) struct Previous {
    pub(super) tree_item: bool,
    pub(super) log: bool,
    pub(super) plank: bool,
    pub(super) mined_tree: bool,
    pub(super) crafted_plank: bool,
}

pub(super) struct Tutorial {
    pub(super) step: Step,
    pub(super) waiting: u32,
    moved: bool,
    turned: bool,
    move_ticks: u32,
    look_ticks: u32,
    move_finished: Option<u32>,
    look_finished: bool,
    reset_count: u32,
    pub(super) break_progress: f32,
}

impl Tutorial {
    pub(super) fn new(step: Step) -> Self {
        Self {
            step,
            waiting: 0,
            moved: false,
            turned: false,
            move_ticks: 0,
            look_ticks: 0,
            move_finished: None,
            look_finished: false,
            reset_count: 0,
            break_progress: 0.0,
        }
    }

    /// Returns whether the persisted step changed.
    fn set_step(&mut self, step: Step) -> bool {
        if self.step == step {
            return false;
        }
        *self = Self::new(step);
        true
    }

    pub(super) fn input(&mut self) {
        self.moved = true;
    }
    pub(super) fn mouse(&mut self, x: f64, y: f64) {
        self.turned |= x.abs() > 0.01 || y.abs() > 0.01;
    }

    pub(super) fn tick(&mut self, survival: bool, previous: &Previous) -> bool {
        self.waiting = self.waiting.saturating_add(1);
        if self.step == Step::Movement {
            self.move_ticks += u32::from(std::mem::take(&mut self.moved));
            self.look_ticks += u32::from(std::mem::take(&mut self.turned));
            if self.move_ticks > 40 && self.move_finished.is_none() {
                self.move_finished = Some(self.waiting);
            }
            self.look_finished |= self.look_ticks > 40;
            if self.move_finished.is_some() && self.look_finished {
                return self.set_step(if survival { Step::FindTree } else { Step::None });
            }
        } else if self.step != Step::None && !survival {
            return self.set_step(Step::None);
        } else if self.waiting == 1 {
            match self.step {
                Step::FindTree if previous.tree_item || previous.mined_tree => {
                    return self.set_step(Step::CraftPlanks);
                }
                Step::PunchTree if previous.log || previous.mined_tree => {
                    return self.set_step(Step::CraftPlanks);
                }
                Step::CraftPlanks if previous.plank || previous.crafted_plank => {
                    return self.set_step(Step::None);
                }
                _ => {}
            }
        }
        false
    }

    pub(super) fn look_at_tree(&mut self) -> bool {
        self.step == Step::FindTree && self.set_step(Step::PunchTree)
    }
    pub(super) fn destroy(&mut self, is_log: bool, progress: f32) -> bool {
        if self.step != Step::PunchTree {
            return false;
        }
        if is_log && progress > 0.0 {
            self.break_progress = progress;
            if progress >= 1.0 {
                return self.set_step(Step::OpenInventory);
            }
        } else {
            self.break_progress = 0.0;
            if is_log {
                self.reset_count = self.reset_count.saturating_add(1);
            }
        }
        false
    }
    pub(super) fn open_inventory(&mut self) -> bool {
        self.step == Step::OpenInventory && self.set_step(Step::CraftPlanks)
    }
    pub(super) fn get_item(&mut self, tree: bool, log: bool, plank: bool) -> bool {
        match self.step {
            Step::FindTree if tree => self.set_step(Step::CraftPlanks),
            Step::PunchTree if log => self.set_step(Step::CraftPlanks),
            Step::CraftPlanks if plank => self.set_step(Step::None),
            _ => false,
        }
    }
    pub(super) fn hint(&self) -> Option<(Hint, Option<f32>)> {
        match self.step {
            Step::Movement if self.waiting >= 100 && self.move_finished.is_none() => {
                Some((Hint::Move, Some(self.move_ticks as f32 / 40.0)))
            }
            Step::Movement
                if !self.look_finished
                    && self
                        .move_finished
                        .is_some_and(|t| self.waiting.saturating_sub(t) >= 20)
                    && self.waiting >= 100 =>
            {
                Some((Hint::Look, Some(self.look_ticks as f32 / 40.0)))
            }
            Step::FindTree if self.waiting >= 6000 => Some((Hint::FindTree, None)),
            Step::PunchTree if self.waiting >= 600 || self.reset_count > 3 => {
                Some((Hint::PunchTree, Some(self.break_progress)))
            }
            Step::OpenInventory if self.waiting >= 600 => Some((Hint::OpenInventory, None)),
            Step::CraftPlanks if self.waiting >= 1200 => Some((Hint::CraftPlanks, None)),
            _ => None,
        }
    }
}

impl super::Game<'_> {
    /// `Tutorial.setStep` persists immediately so it survives leaving a world.
    pub(super) fn persist_tutorial_step(&mut self) {
        self.settings.file.set(
            "tutorialStep",
            horizon_client::options_file::V::Int(self.tutorial.step as i32),
        );
        self.settings.save(&Self::options_path());
    }
}

impl super::Game<'_> {
    pub(super) fn reset_tutorial(&mut self) {
        self.tutorial = Tutorial::new(Step::from_option(self.settings.file.int("tutorialStep")));
        self.tutorial_toasts.clear();
    }

    fn tutorial_tagged(&self, item: bool, tag: &str, id: &str) -> bool {
        let items = self.res.items();
        let tags = if item {
            &items.item_tags
        } else {
            &items.block_tags
        };
        tags.get(tag).is_some_and(|members| members.contains(id))
    }

    pub(super) fn tutorial_get_item(&mut self, stack: Option<&horizon_client::items::ItemStack>) {
        // The server thread's settings are a stale copy of the window's: a
        // guest's tutorial is their own client's to record.
        if self.options.dedicated.is_some()
            || self.serving.is_some()
            || self.lan_acting.is_some()
            || self.title.is_some()
            || self.player.is_none()
        {
            return;
        }
        let Some(stack) = stack else { return };
        let id = &*stack.item;
        let tree = self.tutorial_tagged(true, "minecraft:completes_find_tree_tutorial", id);
        let log = self.tutorial_tagged(true, "minecraft:logs", id);
        let plank = self.tutorial_tagged(true, "minecraft:planks", id);
        if self.tutorial.get_item(tree, log, plank) {
            self.persist_tutorial_step();
        }
    }

    /// `AbstractContainerMenu.doClick`'s `updateTutorialInventoryAction` for
    /// a PICKUP or QUICK_MOVE click: `BundleTutorial.onInventoryAction` with
    /// the carried stack and the clicked slot's stack after the click.
    /// Called from the menu engine's and the server prediction's tails, once
    /// per click; the `click_inventory` fallback for a screen the engine
    /// does not model does not reach it.
    pub(super) fn tutorial_click(
        &mut self,
        slot: Option<usize>,
        button: i32,
        input: horizon_client::menu::Input,
    ) {
        use horizon_client::menu::Input;
        if !matches!(input, Input::Pickup | Input::QuickMove) || !matches!(button, 0 | 1) {
            return;
        }
        // As `tutorial_get_item`: a guest's tutorial is their own client's
        // to record.
        if self.options.dedicated.is_some()
            || self.serving.is_some()
            || self.lan_acting.is_some()
            || self.title.is_some()
            || self.player.is_none()
        {
            return;
        }
        if self.settings.file.bool("hideBundleTutorial") {
            return;
        }
        let carried = self.carried.clone();
        let clicked = slot.and_then(|s| self.slot_view(s));
        let action = bundle_action(
            carried.as_ref().map(|s| &*s.item),
            clicked.as_ref().map(|s| &*s.item),
            button == 0,
        );
        match action {
            BundleAction::Show => self.show_bundle_toast(),
            BundleAction::Clear => self.clear_bundle_toast(),
            BundleAction::Nothing => {}
        }
    }

    /// `BundleTutorial.showToast`: the old timed toast out, then the insert
    /// hint (`TutorialToast` with the right-click icon, 160 ticks).
    fn show_bundle_toast(&mut self) {
        self.tutorial_toasts
            .retain(|t| t.hint != Hint::BundleInsert);
        if self.toast_allowed("tutorial", Hint::BundleInsert.name()) {
            let toast = self.tutorial_toast(Hint::BundleInsert, Some(0.0));
            self.tutorial_toasts.push(toast);
        }
    }

    /// `BundleTutorial.clearToast`: the timed toast out, and the tutorial
    /// hidden for good (`Options.hideBundleTutorial`, saved at once).
    fn clear_bundle_toast(&mut self) {
        self.tutorial_toasts
            .retain(|t| t.hint != Hint::BundleInsert);
        self.settings.file.set(
            "hideBundleTutorial",
            horizon_client::options_file::V::Bool(true),
        );
        self.settings.save(&Self::options_path());
    }

    pub(super) fn tutorial_destroy(
        &mut self,
        state: horizon_world::registry::BlockStateId,
        progress: f32,
    ) {
        // The server thread's settings are a stale copy of the window's: a
        // guest's tutorial is their own client's to record.
        if self.options.dedicated.is_some()
            || self.serving.is_some()
            || self.lan_acting.is_some()
            || self.title.is_some()
            || self.player.is_none()
        {
            return;
        }
        let name = &self.res.facts().get(state).name;
        let is_log = self.tutorial_tagged(false, "minecraft:logs", name);
        if self.tutorial.destroy(is_log, progress) {
            self.persist_tutorial_step();
        }
    }

    pub(super) fn tick_tutorial(&mut self) {
        use horizon_client::actions::Action;
        if self.title.is_some()
            || self.player.is_none()
            || self.options.dedicated.is_some()
            || self.serving.is_some()
        {
            return;
        }
        // Minecraft.tick: also show this in a single-player world once it is
        // published to LAN, but not merely because its client uses memory networking.
        if !self.settings.file.bool("joinedFirstServer")
            && (!self.has_singleplayer_server() || self.is_published())
        {
            // ToastManager.addToast: a mod may cancel it; the hint is still
            // spent (`joinedFirstServer`), as vanilla sets it either way.
            if self.toast_allowed("tutorial", Hint::SocialInteractions.name()) {
                let toast = self.tutorial_toast(Hint::SocialInteractions, Some(0.0));
                self.tutorial_toasts.push(toast);
            }
            self.settings.file.set(
                "joinedFirstServer",
                horizon_client::options_file::V::Bool(true),
            );
            self.settings.save(&Self::options_path());
        }
        if self.screen == super::Screen::Playing
            && ([
                Action::Forward,
                Action::Left,
                Action::Back,
                Action::Right,
                Action::Jump,
            ]
            .into_iter()
            .any(|action| self.keys.held(action))
                || self
                    .pad_move()
                    .is_some_and(|[left, forward]| left.abs() > 0.3 || forward.abs() > 0.3))
        {
            self.tutorial.input();
        }
        let items = self.res.items();
        let in_tag =
            |tag: &str, id: &str| items.item_tags.get(tag).is_some_and(|set| set.contains(id));
        let mut previous = Previous::default();
        if self.tutorial.waiting == 0 && !matches!(self.tutorial.step, Step::Movement | Step::None)
        {
            for stack in self
                .inventory
                .iter()
                .chain(self.armor.iter())
                .flatten()
                .chain(self.offhand.iter())
            {
                previous.tree_item |= in_tag("minecraft:completes_find_tree_tutorial", &stack.item);
                previous.log |= in_tag("minecraft:logs", &stack.item);
                previous.plank |= in_tag("minecraft:planks", &stack.item);
            }
            if let Some(mined) = self.stats.values.get("minecraft:mined")
                && let Some(tree) = items
                    .block_tags
                    .get("minecraft:completes_find_tree_tutorial")
            {
                previous.mined_tree = mined
                    .iter()
                    .any(|(id, count)| *count > 0 && tree.contains(id));
            }
            if let Some(crafted) = self.stats.values.get("minecraft:crafted")
                && let Some(planks) = items.item_tags.get("minecraft:planks")
            {
                previous.crafted_plank = crafted
                    .iter()
                    .any(|(id, count)| *count > 0 && planks.contains(id));
            }
        }
        let survival = self.mode == horizon_client::command::args::GameMode::Survival;
        if self.tutorial.tick(survival, &previous) {
            self.persist_tutorial_step();
        }
        if self.tutorial.step == Step::FindTree
            && self.pick_entity_hit().is_none()
            && let Some(hit) = self.pick()
        {
            let name = &self
                .res
                .facts()
                .get(self.world.block(hit.pos[0], hit.pos[1], hit.pos[2]))
                .name;
            if self.tutorial_tagged(false, "minecraft:completes_find_tree_tutorial", name)
                && self.tutorial.look_at_tree()
            {
                self.persist_tutorial_step();
            }
        }
    }
}

pub(super) struct HintToast {
    hint: Hint,
    lines: Vec<(horizon_client::text::Text, bool)>,
    title_lines: usize,
    progress: Option<f32>,
    smooth: f32,
    last_smooth: i64,
    wanted: bool,
    slot: Option<usize>,
    slots: usize,
    slide: horizon_client::toasts::Slide,
    /// A mod cancelled it (`ToastAddEvent`): it never takes a slot, and
    /// stays only so the hint isn't offered again while it lasts.
    cancelled: bool,
}

impl super::Game<'_> {
    pub(super) fn hide_social_tutorial(&mut self) {
        for toast in &mut self.tutorial_toasts {
            if toast.hint == Hint::SocialInteractions {
                toast.wanted = false;
            }
        }
    }

    pub(super) fn tutorial_toast_slots(&self) -> u32 {
        self.tutorial_toasts
            .iter()
            .filter_map(|t| t.slot.map(|s| ((1u32 << t.slots) - 1) << s))
            .fold(0, |a, b| a | b)
    }

    fn tutorial_toast(&self, hint: Hint, progress: Option<f32>) -> HintToast {
        use horizon_client::{keybinds, text::Text};
        let key = |mapping: &str| keybinds::display_name(self.settings.keys.get(mapping)).plain();
        let (title_key, fallback, description_key, description, icon_args) = match hint {
            Hint::Move => (
                "tutorial.move.title",
                "Move with %1$s, %2$s, %3$s, %4$s",
                "tutorial.move.description",
                "Jump with %1$s",
                vec![
                    key("key.forward"),
                    key("key.left"),
                    key("key.back"),
                    key("key.right"),
                ],
            ),
            Hint::Look => (
                "tutorial.look.title",
                "Look around",
                "tutorial.look.description",
                "Use your mouse to turn",
                vec![],
            ),
            Hint::FindTree => (
                "tutorial.find_tree.title",
                "Find a tree",
                "tutorial.find_tree.description",
                "Punch it to collect wood",
                vec![],
            ),
            Hint::PunchTree => (
                "tutorial.punch_tree.title",
                "Punch the tree",
                "tutorial.punch_tree.description",
                "Hold %1$s to break",
                vec![],
            ),
            Hint::OpenInventory => (
                "tutorial.open_inventory.title",
                "Open inventory",
                "tutorial.open_inventory.description",
                "Press %1$s",
                vec![],
            ),
            Hint::SocialInteractions => (
                "tutorial.socialInteractions.title",
                "Social Interactions",
                "tutorial.socialInteractions.description",
                "Press %1$s to open social interactions",
                vec![],
            ),
            Hint::BundleInsert => (
                "tutorial.bundleInsert.title",
                "Use a Bundle",
                "tutorial.bundleInsert.description",
                "Right Click to add items",
                vec![],
            ),
            Hint::CraftPlanks => (
                "tutorial.craft_planks.title",
                "Craft wooden planks",
                "tutorial.craft_planks.description",
                "The recipe book can help",
                vec![],
            ),
        };
        let substitute = |mut text: String, values: &[String]| {
            for (i, value) in values.iter().enumerate() {
                text = text.replace(&format!("%{}$s", i + 1), value);
                text = text.replacen("%s", value, 1);
            }
            text
        };
        let title = substitute(self.translate(title_key, fallback), &icon_args);
        let desc_args = match hint {
            Hint::Move => vec![key("key.jump")],
            Hint::PunchTree => vec![key("key.attack")],
            Hint::OpenInventory => vec![key("key.inventory")],
            Hint::SocialInteractions => vec![key("key.socialInteractions")],
            _ => vec![],
        };
        let description = substitute(self.translate(description_key, description), &desc_args);
        let font = &self.gui.atlas.font;
        let mut lines = font.split_lines(&Text::literal(title), 126.0);
        let title_lines = lines.len();
        lines.extend(font.split_lines(&Text::literal(description), 126.0));
        let height = 10 + 11 * lines.len().max(2);
        let slots = height.div_ceil(32);
        HintToast {
            hint,
            lines,
            title_lines,
            progress,
            smooth: 0.0,
            last_smooth: 0,
            wanted: true,
            slot: None,
            slots,
            slide: Default::default(),
            cancelled: false,
        }
    }

    pub(super) fn draw_tutorial_toasts(
        &mut self,
        batch: &mut horizon_client::hud::HudBatch,
        hidden: bool,
    ) {
        let wanted = self.tutorial.hint();
        for t in &mut self.tutorial_toasts {
            if matches!(t.hint, Hint::SocialInteractions | Hint::BundleInsert) {
                continue;
            }
            t.wanted = wanted.is_some_and(|(hint, _)| hint == t.hint);
            if t.wanted {
                t.progress = wanted.and_then(|(_, progress)| progress);
            }
        }
        if let Some((hint, progress)) = wanted
            && !self
                .tutorial_toasts
                .iter()
                .any(|t| t.wanted && t.hint == hint)
        {
            let cancelled = !self.toast_allowed("tutorial", hint.name());
            let toast = self.tutorial_toast(hint, progress);
            self.tutorial_toasts.push(HintToast { cancelled, ..toast });
        }
        let mut used = self.toast_slots_used();
        for t in &mut self.tutorial_toasts {
            if t.slot.is_none() && t.wanted && !t.cancelled && t.slots <= Self::TOAST_SLOTS {
                let mask = (1u32 << t.slots) - 1;
                if let Some(slot) =
                    (0..=Self::TOAST_SLOTS - t.slots).find(|s| used & (mask << s) == 0)
                {
                    t.slot = Some(slot);
                    used |= mask << slot;
                }
            }
        }
        let atlas = &self.gui.atlas;
        let mut i = 0;
        while i < self.tutorial_toasts.len() {
            let t = &mut self.tutorial_toasts[i];
            if t.slot.is_none() {
                if !t.wanted {
                    self.tutorial_toasts.remove(i);
                } else {
                    i += 1;
                }
                continue;
            }
            let (sound, finished) = t.slide.update_now(|fully| {
                t.wanted
                    && match t.hint {
                        Hint::SocialInteractions => social_hint_progress(fully).0,
                        Hint::BundleInsert => bundle_hint_progress(fully).0,
                        _ => true,
                    }
            });
            if let Some(show) = sound {
                let event = if show { "ui.toast.in" } else { "ui.toast.out" };
                self.audio
                    .play(&format!("minecraft:{event}"), None, 1.0, 1.0);
            }
            if finished {
                self.tutorial_toasts.remove(i);
                continue;
            }
            if t.hint == Hint::SocialInteractions {
                let (_, progress) = social_hint_progress(t.slide.fully_for);
                t.progress = Some(progress);
                t.smooth = progress;
            } else if t.hint == Hint::BundleInsert {
                let (_, progress) = bundle_hint_progress(t.slide.fully_for);
                t.progress = Some(progress);
                t.smooth = progress;
            } else if let Some(progress) = t.progress {
                let delta = ((t.slide.fully_for - t.last_smooth) as f32 / 100.0).clamp(0.0, 1.0);
                t.smooth += (progress - t.smooth) * delta;
                t.last_smooth = t.slide.fully_for;
            }
            if !hidden {
                let height = (10 + 11 * t.lines.len().max(2)) as f32;
                let x = batch.width - 160.0 * t.slide.portion;
                let y = 32.0 * t.slot.unwrap_or_default() as f32;
                horizon_client::ui::nine_slice(
                    batch,
                    atlas,
                    "gui/sprites/toast/tutorial",
                    x,
                    y,
                    160.0,
                    height,
                    u32::MAX,
                );
                let icon = match t.hint {
                    Hint::Move => "movement_keys",
                    Hint::Look => "mouse",
                    Hint::FindTree | Hint::PunchTree => "tree",
                    Hint::OpenInventory => "recipe_book",
                    Hint::CraftPlanks => "wooden_planks",
                    Hint::SocialInteractions => "social_interactions",
                    Hint::BundleInsert => "right_click",
                };
                batch.sprite_scaled(
                    atlas,
                    &format!("gui/sprites/toast/{icon}"),
                    x + 6.0,
                    y + 6.0,
                    20.0,
                    20.0,
                    u32::MAX,
                );
                let text_y = y + 7.0 + ((t.lines.len().max(2) - t.lines.len()) * 11) as f32 / 2.0;
                for (n, (line, _)) in t.lines.iter().enumerate() {
                    batch.text_styled(
                        atlas,
                        line,
                        x + 30.0,
                        text_y + 11.0 * n as f32,
                        if n < t.title_lines {
                            0xFF50_0050
                        } else {
                            0xFF00_0000
                        },
                        false,
                    );
                }
                if let Some(progress) = t.progress {
                    batch.fill(atlas, x + 3.0, y + height - 4.0, 154.0, 1.0, u32::MAX);
                    let color = if progress >= t.smooth {
                        0xFF00_5500
                    } else {
                        0xFF55_0000
                    };
                    batch.fill(
                        atlas,
                        x + 3.0,
                        y + height - 4.0,
                        154.0 * t.smooth.clamp(0.0, 1.0),
                        1.0,
                        color,
                    );
                }
            }
            i += 1;
        }
    }
}

/// TutorialToast.update uses the time fully visible (not the slide-in time),
/// and hides only after 8000 ms. Its timed bar does not use progress smoothing.
fn social_hint_progress(fully_visible_ms: i64) -> (bool, f32) {
    (
        fully_visible_ms <= 8000,
        (fully_visible_ms as f32 / 8000.0).min(1.0),
    )
}

/// `BundleTutorial`'s timed toast (`Tutorial$TimedToast`, 160 ticks):
/// the same 8000 ms window as the social hint, filled as it shows.
fn bundle_hint_progress(fully_visible_ms: i64) -> (bool, f32) {
    (
        fully_visible_ms <= 8000,
        (fully_visible_ms as f32 / 8000.0).min(1.0),
    )
}

/// What `BundleTutorial.onInventoryAction` does for a click, from the
/// carried stack and the clicked slot's stack after the click: a primary
/// click with something carried onto a bundle shows the insert hint, a
/// secondary click clears it (and hides it for good), as does a secondary
/// click on another stack while carrying a bundle.
fn bundle_action(carried: Option<&str>, clicked: Option<&str>, primary: bool) -> BundleAction {
    let is_bundle = |item: Option<&str>| item.is_some_and(|i| i == "minecraft:bundle");
    if carried.is_some() && is_bundle(clicked) {
        if primary {
            BundleAction::Show
        } else {
            BundleAction::Clear
        }
    } else if is_bundle(carried) && clicked.is_some() && !primary {
        BundleAction::Clear
    } else {
        BundleAction::Nothing
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BundleAction {
    Show,
    Clear,
    Nothing,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn social_hint_fills_for_eight_seconds_before_hiding() {
        assert_eq!(social_hint_progress(0), (true, 0.0));
        assert_eq!(social_hint_progress(4000), (true, 0.5));
        assert_eq!(social_hint_progress(8000), (true, 1.0));
        assert_eq!(social_hint_progress(8001), (false, 1.0));
    }

    #[test]
    fn social_hint_counts_from_full_visibility_and_finishes_sliding_out() {
        let mut slide = horizon_client::toasts::Slide::default();
        for (now, visible) in [(0, true), (600, true), (8600, true), (8601, false)] {
            let (_, finished) = slide.update(now, |fully| social_hint_progress(fully).0);
            assert!(!finished);
            assert_eq!(social_hint_progress(slide.fully_for).0, visible);
        }
        let (_, finished) = slide.update(9202, |fully| social_hint_progress(fully).0);
        assert!(finished);
    }

    #[test]
    fn craft_planks_hint_toast_appears_after_delay_and_clears_on_planks() {
        let mut tutorial = Tutorial::new(Step::CraftPlanks);
        tutorial.waiting = 1199;
        assert_eq!(tutorial.hint(), None);

        tutorial.waiting = 1200;
        assert_eq!(tutorial.hint(), Some((Hint::CraftPlanks, None)));

        // Receiving an unrelated item (e.g. log or stick) does not complete the step
        let changed = tutorial.get_item(false, true, false);
        assert!(!changed);
        assert_eq!(tutorial.step, Step::CraftPlanks);
        assert_eq!(tutorial.hint(), Some((Hint::CraftPlanks, None)));

        // Receiving planks completes the tutorial step and dismisses the hint toast
        let changed = tutorial.get_item(false, false, true);
        assert!(changed);
        assert_eq!(tutorial.step, Step::None);
        assert_eq!(tutorial.hint(), None);
    }

    #[test]
    fn bundle_hint_fills_for_eight_seconds_before_hiding() {
        assert_eq!(bundle_hint_progress(0), (true, 0.0));
        assert_eq!(bundle_hint_progress(4000), (true, 0.5));
        assert_eq!(bundle_hint_progress(8000), (true, 1.0));
        assert_eq!(bundle_hint_progress(8001), (false, 1.0));
    }

    #[test]
    fn bundle_action_follows_the_inventory_click() {
        let bundle = Some("minecraft:bundle");
        let stone = Some("minecraft:stone");
        // A primary click onto a bundle, carrying anything, shows the hint.
        assert_eq!(bundle_action(bundle, bundle, true), BundleAction::Show);
        assert_eq!(bundle_action(stone, bundle, true), BundleAction::Show);
        // With an empty hand there is nothing carried onto it.
        assert_eq!(bundle_action(None, bundle, true), BundleAction::Nothing);
        // A secondary click on a bundle clears it.
        assert_eq!(bundle_action(bundle, bundle, false), BundleAction::Clear);
        assert_eq!(bundle_action(stone, bundle, false), BundleAction::Clear);
        // A secondary click elsewhere while carrying a bundle clears it too.
        assert_eq!(bundle_action(bundle, stone, false), BundleAction::Clear);
        assert_eq!(bundle_action(bundle, None, false), BundleAction::Nothing);
        // A primary click elsewhere never shows it.
        assert_eq!(bundle_action(bundle, stone, true), BundleAction::Nothing);
        assert_eq!(bundle_action(None, None, true), BundleAction::Nothing);
    }

    #[test]
    fn initial_tick_with_planks_clears_craft_planks_step() {
        let mut tutorial = Tutorial::new(Step::CraftPlanks);
        let previous = Previous {
            plank: true,
            ..Default::default()
        };
        assert!(tutorial.tick(true, &previous));
        assert_eq!(tutorial.step, Step::None);
        assert_eq!(tutorial.hint(), None);
    }
}
