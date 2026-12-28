//! Faces registered during play for text-changed cards and custom-text stack abilities.
//!
//! A match's printed faces are built once from its card records. When a text-changing effect
//! alters a card's rules text or type line (`ObjectView::text` / `type_line`), a cost reduction
//! changes what a card in hand costs (`ObjectView::cost`), or an ability on
//! the stack, or one a script puts there, carries non-printed text (`StackItem::Ability::text`),
//! these helpers append a matching [`ListedFace`] to the list, which the host notices by its
//! length and prepares.

use kit_ui::input::FaceId;
use vellum_protocol::card_records::{CardRecords, PrintingIx};
use vellum_protocol::prompt::{ModeOption, PromptView, Purpose, ShapeBody};
use vellum_protocol::protocol::{
    Candidate, CandidateView, CastingName, DesignationView, ObjectId, ObjectView, PlayerView,
    StackItem, Status, ZoneName,
};
use vellum_protocol::script::{Act, Fact};

use super::{ANSWER_RULES_SIZE, FaceList, Faces, ListedFace, STACK_RULES_SIZE, is_face_down_spell};
use crate::words::Words;

/// The announced value of X for the spell in `slot` on `view`'s stack (including a resolving
/// spell), or `None` if `slot` is not a spell on the stack or its controller is still choosing
/// X for it (`Purpose::X`).
#[must_use]
pub fn stack_spell_x(view: &PlayerView, slot: ObjectId) -> Option<u64> {
    let choosing = matches!(
        &view.status,
        Status::Deciding { decision } if decision.prompt.purpose == Purpose::X
    ) && matches!(
        view.stack.last(),
        Some(StackItem::Spell { slot: top, .. }) if *top == slot
    );
    if choosing {
        return None;
    }
    view.stack_with_resolving().find_map(|item| match item {
        StackItem::Spell { slot: s, x, .. } if *s == slot => Some(*x),
        _ => None,
    })
}

/// The declared value of X to display for a spell on the stack, given its printed `mana_cost`
/// and its `StackItem::Spell::x`. Shows a declared zero for spells whose mana cost includes
/// `{X}`, and hides X for non-X spells (`x == 0` with no `{X}` in the cost).
#[must_use]
pub fn declared_x(mana_cost: Option<&str>, stack_x: Option<u64>) -> Option<u64> {
    let x = stack_x?;
    (x > 0 || mana_cost.is_some_and(|cost| cost.contains("{X}"))).then_some(x)
}

impl Faces {
    /// Like [`Self::listed_board_of`], also considering a stack spell's `stack_x`.
    pub fn listed_board_of_with_x(
        &self,
        shown: &ObjectView,
        name: &str,
        stack_x: Option<u64>,
    ) -> (Option<&ListedFace>, Option<u16>) {
        if is_face_down_spell(shown) {
            return self.listed_board_at(self.list.face_down(shown));
        }
        if shown.cost.is_some()
            || shown.type_line.is_some()
            || shown.copy_name.is_some()
            || shows_unsolved(shown)
            || shown.zone == ZoneName::Stack
        {
            let changed = self.listed_board_at(self.list.find_object_with_x(shown, stack_x));
            if changed.1.is_some() {
                return changed;
            }
        }
        if let Some(half) = self.list.half_shown(shown) {
            return self.listed_board_at(Some(half));
        }
        if let Some(ix) = shown.printing {
            let printed = self.listed_board_printing(ix);
            if printed.1.is_some() {
                return printed;
            }
        }
        if let Some(key) = shown.token_printing.as_deref() {
            let token = self.listed_board(key);
            if token.0.is_some() {
                return token;
            }
        }
        if shown.zone == ZoneName::Stack {
            let stack = self.listed_board_at(self.list.find_in(shown.zone, name));
            if stack.1.is_some() {
                return stack;
            }
            return self.listed_board_at(self.list.find(name));
        }
        self.listed_board_at(self.list.find_in(shown.zone, name))
    }

    /// Like [`Self::full_layers_of_object`], also resolving a stack spell's declared X from
    /// `stack_x`.
    #[must_use]
    pub fn full_layers_of_object_with_x(
        &self,
        object: &ObjectView,
        stack_x: Option<u64>,
    ) -> Option<[u16; 2]> {
        self.full_layers(self.list.find_object_with_x(object, stack_x))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ChangedFace {
    base: FaceId,
    name: Option<String>,
    type_line: Option<String>,
    text: Option<String>,
    cost: Option<String>,
    mode: Option<ModeDisplay>,
    declared_x: Option<u64>,
    face: FaceId,
}

/// The chooser shows one option in isolation. The stack emphasizes the announced
/// modes among all the printed options, even when only one was chosen, as a permanent does the
/// paragraph of the anchor word it chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModeDisplay {
    Chooser,
    Announced,
    /// The whole text of a Case that is not solved, its "Solved —" paragraph dimmed.
    Unsolved,
}

/// Whether `object` is a Case whose printed text is shown while it is not solved. Its "Solved —"
/// ability is one it does not have yet (CR 720.3c).
fn shows_unsolved(object: &ObjectView) -> bool {
    object.text.is_none() && (object.designations).contains(&DesignationView::Unsolved)
}

/// The paragraphs of a Case's `rules` that hold before it is solved.
fn unsolved_rules(rules: &str) -> String {
    let held: Vec<&str> = (rules.lines())
        .filter(|line| !line.starts_with("Solved — "))
        .collect();
    held.join("\n")
}

/// What a changed face prints in place of the printed name, type line, rules or cost.
#[derive(Clone, Copy)]
struct Changed<'a> {
    /// The name a copy's exception gives it.
    name: Option<&'a str>,
    type_line: Option<&'a str>,
    rules: Option<&'a str>,
    cost: Option<&'a str>,
    mode: Option<ModeDisplay>,
    declared_x: Option<u64>,
}

impl<'a> Changed<'a> {
    fn object_with_x(object: &'a ObjectView, declared_x: Option<u64>) -> Self {
        Self {
            name: object.copy_name.as_deref(),
            type_line: object.type_line.as_deref(),
            rules: object.text.as_deref().or(object.anchored.as_deref()),
            cost: object.cost.as_deref(),
            // A permanent that chose an anchor word shows its whole text with the other word's
            // paragraph dimmed, as a modal spell on the stack shows the modes not chosen.
            mode: if shows_unsolved(object) {
                Some(ModeDisplay::Unsolved)
            } else {
                (match &object.text {
                    Some(_) => object.zone == ZoneName::Stack,
                    None => object.anchored.is_some(),
                })
                .then_some(ModeDisplay::Announced)
            },
            declared_x,
        }
    }

    /// The face of a modal spell's chooser that shows only the mode whose words are `rules`. A
    /// mode with a `name` shows it as the card's title and its instructions alone beneath.
    fn mode(type_line: Option<&'a str>, rules: &'a str, name: Option<&'a str>) -> Self {
        let rules = name
            .and_then(|name| rules.strip_prefix(name)?.strip_prefix(" \u{2014} "))
            .unwrap_or(rules);
        Changed {
            name,
            type_line,
            rules: Some(rules),
            cost: None,
            mode: Some(ModeDisplay::Chooser),
            declared_x: None,
        }
    }
}

/// Whether `rules` says the lines of `printed` in their order with at least one left out.
fn leaves_out_lines(printed: &str, rules: &str) -> bool {
    let mut said = rules.lines().peekable();
    let mut left_out = false;
    for line in printed.lines() {
        if said.next_if_eq(&line).is_none() {
            left_out = true;
        }
    }
    left_out && said.peek().is_none()
}

/// Whether the face of a spell on the stack, with the text `printed`, already shows its current
/// `rules` by dimming the lines they leave out. A modal spell's face shows its modes instead.
#[must_use]
pub fn dims_unused_lines(printed: &str, rules: &str) -> bool {
    !has_modes(printed) && leaves_out_lines(printed, rules)
}

fn has_modes(printed: &str) -> bool {
    (printed.lines()).any(|line| line.starts_with("• ") || line.starts_with("+ "))
}

/// The table can show an ability with new text after its targets are announced, even
/// when it resolves in that same script. Include both faces. An item may occur twice.
pub fn stack_items(view: &PlayerView) -> impl Iterator<Item = &StackItem> {
    let scripted = view
        .script
        .iter()
        .flat_map(|script| script.beats.iter().flatten())
        .filter_map(|step| match &step.act {
            Act::Emerge { item, .. }
            | Act::Set {
                fact: Fact::Item { item, .. },
            } => Some(item),
            _ => None,
        });
    view.stack_with_resolving().chain(scripted)
}

/// The ability plate that a chooser shows for `option` of `prompt`, where the options are what one
/// ability can do and not modes printed on a card: whether `view`'s resolving ability is a
/// triggered one, and what the plate says. Fabricate and endure ask so (`HZqIS7wFshc` 9:03.5,
/// `nvFECVD1Sfg` 21:05.5), and so does a counter put or removed.
fn answer_plate(
    view: &PlayerView,
    prompt: &PromptView,
    option: &ModeOption,
    words: &Words,
) -> Option<(bool, String)> {
    if !prompt.purpose.answers_are_modes() {
        return None;
    }
    let triggered = match &view.status {
        // Riot is a static ability, and its creature's spell is what resolves.
        _ if prompt.is(Purpose::Riot) => false,
        Status::Deciding { decision } => !matches!(
            decision.resolving,
            Some(StackItem::Ability {
                triggered: false,
                ..
            })
        ),
        _ => true,
    };
    Some((triggered, words.format(&option.label)))
}

impl FaceList {
    /// Registers dynamic faces for any text-changed object or custom-text stack ability in
    /// `view` not already in the list. `words` formats the options that are messages
    /// ([`answer_plate`]). Returns whether any face was added.
    pub fn sync_view(&mut self, view: &PlayerView, words: &Words) -> bool {
        let mut added = self.add_class_sections(view);
        added |= self.sync_face_down(view, words);
        for object in &view.objects {
            let stack_x = (object.zone == ZoneName::Stack)
                .then(|| stack_spell_x(view, object.slot))
                .flatten();
            added |= self.sync_object_face(object, stack_x);
        }
        // A spell that resolves in the same update as its cast may show its modes or declared
        // X only in the script, before its card reaches the graveyard.
        added |= self.sync_script_spells(view, words);
        added |= self.sync_options(view, words);
        if let Status::Deciding { decision } = &view.status {
            for candidate in &decision.candidates {
                match candidate.option {
                    Candidate::Cast { slot, face, .. } => {
                        let object = view.objects.iter().find(|object| object.slot == slot);
                        added |= object
                            .and_then(|object| self.face_of(object.name.as_deref()?, face))
                            .is_some_and(|base| self.add_half(base));
                        if let Some(object) = object
                            && let Some((base, changed)) = self.cast_choice(object, candidate)
                            && (changed.rules.is_some() || changed.cost.is_some())
                        {
                            added |= self.add_text_face(base, changed);
                        }
                    }
                    Candidate::Activate { slot, .. } | Candidate::PlotTop { slot } => {
                        if let Some(rules) = candidate.text.as_deref()
                            && let Some(object) =
                                view.objects.iter().find(|object| object.slot == slot)
                            && let Some(source) = self.activation_choice_source(object)
                        {
                            added |= self.add_custom_plate(
                                source,
                                false,
                                true,
                                rules,
                                (None, STACK_RULES_SIZE, None),
                                false,
                            );
                        }
                    }
                    Candidate::Trigger { source, .. } => {
                        let object =
                            source.and_then(|slot| view.objects.iter().find(|o| o.slot == slot));
                        let printing = object.and_then(|object| object.printing);
                        let label = words.format(&candidate.label);
                        let name = object.and_then(|object| object.name.as_deref());
                        if let Some(rules) = candidate.text.as_deref()
                            && let Some(source) =
                                self.ability_source(name.unwrap_or(&label), printing)
                        {
                            let look = (None, STACK_RULES_SIZE, None);
                            added |= self.add_custom_plate(source, true, false, rules, look, false);
                        }
                    }
                    _ => {}
                }
            }
        }
        for item in stack_items(view) {
            if let StackItem::Ability {
                name,
                chapters: Some(_),
                ..
            } = item
                && let Some(source) = self.ability_source(name, view.ability_printing(item))
            {
                added |= self.add_scroll(source);
            }
            let StackItem::Ability {
                name,
                triggered,
                text: Some(rules),
                title,
                speed,
                ..
            } = item
            else {
                continue;
            };
            if speed.is_some() {
                added |= self.add_inherent(name);
            }
            let Some(source) = self.ability_source(name, view.ability_printing(item)) else {
                continue;
            };
            added |= self.add_custom_plate(
                source,
                *triggered,
                false,
                rules,
                (title.as_deref(), STACK_RULES_SIZE, *speed),
                false,
            );
        }
        added
    }

    /// Registers the face of each option of an open chooser ([`Self::mode_face`]). Returns whether
    /// any was added.
    fn sync_options(&mut self, view: &PlayerView, words: &Words) -> bool {
        let mut added = false;
        if let Status::Deciding { decision } = &view.status
            && let ShapeBody::Mode {
                about,
                selection: Some(selection),
                ..
            } = &decision.prompt.body
            && let Some(slot) = about.first()
            && let Some(object) = view.objects.iter().find(|o| o.slot == *slot)
            && let Some(base) = self.find_printed_object(object)
        {
            // An option that creates a token shows the token's own card, and one that puts a card
            // onto the battlefield face down shows a face-down card.
            let own = |option: &&ModeOption| option.token_printing.is_none() && !option.face_down;
            for option in selection.options.iter().filter(own) {
                if let Some((triggered, rules)) =
                    answer_plate(view, &decision.prompt, option, words)
                {
                    added |= self.add_custom_plate(
                        base,
                        triggered,
                        false,
                        &rules,
                        (None, ANSWER_RULES_SIZE, None),
                        decision.prompt.is(Purpose::Riot),
                    );
                    continue;
                }
                // A mode's label is its printed text, which the session sends as a literal. Any
                // other message, such as one of learn's actions, is words alone.
                let Some(label) = option.label.as_literal() else {
                    continue;
                };
                let type_line = object.type_line.as_deref();
                added |=
                    self.add_text_face(base, Changed::mode(type_line, label, option.card_title()));
            }
        }
        added
    }

    fn sync_script_spells(&mut self, view: &PlayerView, words: &Words) -> bool {
        let mut added = false;
        let steps = view
            .script
            .iter()
            .flat_map(|script| script.beats.iter().flatten());
        let script_x: Vec<(ObjectId, u64)> = steps
            .clone()
            .filter_map(|step| match &step.act {
                Act::Fly {
                    item: Some(StackItem::Spell { slot, x, .. }),
                    ..
                }
                | Act::Set {
                    fact:
                        Fact::Item {
                            item: StackItem::Spell { slot, x, .. },
                            ..
                        },
                } => Some((*slot, *x)),
                _ => None,
            })
            .collect();
        for step in steps {
            if let Some(object) = step.act.object()
                && object.zone == ZoneName::Stack
            {
                // A countered spell can be face down only in the script.
                if is_face_down_spell(object) {
                    added |= self.add_face_down_object(object, words);
                    continue;
                }
                let mut registered = false;
                if let Act::Fly {
                    item: Some(StackItem::Spell { x, .. }),
                    ..
                } = &step.act
                {
                    added |= self.sync_object_face(object, Some(*x));
                    registered = true;
                }
                for &(slot, x) in &script_x {
                    if slot == object.slot {
                        added |= self.sync_object_face(object, Some(x));
                        registered = true;
                    }
                }
                if let Some(x) = stack_spell_x(view, object.slot) {
                    added |= self.sync_object_face(object, Some(x));
                    registered = true;
                }
                if !registered || object.text.is_some() {
                    added |= self.sync_object_face(object, None);
                }
            } else if let Act::Set {
                fact:
                    Fact::Item {
                        item: StackItem::Spell { slot, x, .. },
                        ..
                    },
            } = &step.act
                && let Some(object) = view.objects.iter().find(|o| o.slot == *slot)
            {
                added |= self.sync_object_face(object, Some(*x));
                added |= self.sync_split_x(object, *x);
            }
        }
        added
    }

    /// Like [`Self::find_object`], also resolving a stack spell's declared X from `view`.
    #[must_use]
    pub fn find_object_in_view(&self, object: &ObjectView, view: &PlayerView) -> Option<FaceId> {
        let stack_x = (object.zone == ZoneName::Stack)
            .then(|| stack_spell_x(view, object.slot))
            .flatten();
        self.find_object_with_x(object, stack_x)
    }

    /// Like [`Self::find_object`], resolving a stack spell's declared X from `stack_x`.
    #[must_use]
    pub fn find_object_with_x(&self, object: &ObjectView, stack_x: Option<u64>) -> Option<FaceId> {
        if is_face_down_spell(object) || object.printed_name().is_none() {
            return self.face_down(object);
        }
        let base = self.find_printed_object(object)?;
        let declared_x = (object.zone == ZoneName::Stack)
            .then(|| {
                let cost = self
                    .faces
                    .get(usize::from(base.0))?
                    .text
                    .mana_cost
                    .as_deref();
                declared_x(cost, stack_x)
            })
            .flatten();
        if object.type_line.is_some()
            || object.copy_name.is_some()
            || object.text.is_some()
            || object.anchored.is_some()
            || shows_unsolved(object)
            || object.cost.is_some()
            || declared_x.is_some()
        {
            return self
                .find_changed_object(base, object, declared_x)
                .or(Some(base));
        }
        Some(base)
    }

    pub(super) fn sync_object_face(&mut self, object: &ObjectView, stack_x: Option<u64>) -> bool {
        let Some(base) = self.find_printed_object(object) else {
            return false;
        };
        // Register the stack picture before applying any changes to its text or cost.
        let spell = (object.zone == ZoneName::Stack)
            .then(|| self.add_permanent_spell(base))
            .flatten();
        let base = spell.unwrap_or(base);
        let printed_cost = self
            .faces
            .get(usize::from(base.0))
            .and_then(|face| face.text.mana_cost.as_deref());
        let declared_x = declared_x(printed_cost, stack_x);
        if object.type_line.is_none()
            && object.copy_name.is_none()
            && object.text.is_none()
            && object.anchored.is_none()
            && !shows_unsolved(object)
            && object.cost.is_none()
            && declared_x.is_none()
        {
            return spell.is_some();
        }
        self.add_text_face(base, Changed::object_with_x(object, declared_x)) || spell.is_some()
    }

    /// Zero-allocation lookup of a previously registered text-changed face.
    pub(super) fn find_changed_object(
        &self,
        base: FaceId,
        object: &ObjectView,
        declared_x: Option<u64>,
    ) -> Option<FaceId> {
        self.text_face(base, Changed::object_with_x(object, declared_x))
    }

    /// The face that a chooser shows for `option` of `prompt`, about `object` of `view`: the
    /// card's face with only that mode's words, or the plate of what an ability can do. None for an
    /// option that is words alone.
    #[must_use]
    pub fn mode_face(
        &self,
        view: &PlayerView,
        prompt: &PromptView,
        object: &ObjectView,
        option: &ModeOption,
        words: &Words,
    ) -> Option<FaceId> {
        let base = self.find_printed_object(object)?;
        if let Some((triggered, rules)) = answer_plate(view, prompt, option, words) {
            return self.custom_plate(base, (triggered, false), &rules, None);
        }
        let rules = option.label.as_literal()?;
        self.text_face(
            base,
            Changed::mode(object.type_line.as_deref(), rules, option.card_title()),
        )
    }

    /// The face of one way to cast the card, with its rules text for that choice.
    #[must_use]
    pub fn cast_choice_face(
        &self,
        object: &ObjectView,
        candidate: &CandidateView,
    ) -> Option<FaceId> {
        let (base, changed) = self.cast_choice(object, candidate)?;
        Some(self.text_face(base, changed).unwrap_or(base))
    }

    fn cast_choice<'a>(
        &self,
        object: &'a ObjectView,
        candidate: &'a CandidateView,
    ) -> Option<(FaceId, Changed<'a>)> {
        let Candidate::Cast {
            face,
            ref casting_costs,
            ..
        } = candidate.option
        else {
            return None;
        };
        let (base, type_line) = self.cast_choice_base(object, face)?;
        let cost = casting_costs.iter().find(|cost| {
            cost.kind == CastingName::Alternative
                    // Collecting evidence can change what the whole spell costs.
                    || cost.kind == CastingName::Evidence && !cost.mana.is_empty()
                    // A cost with a part that is not mana has words, which only a caption can say.
                    || cost.kind.replaces_printed_cost() && !cost.mana.contains(' ')
        });
        let cost = cost.map(|cost| {
            if cost.mana.is_empty() {
                "{0}"
            } else {
                cost.mana.as_str()
            }
        });
        Some((
            base,
            Changed {
                name: None,
                type_line,
                rules: candidate.text.as_deref(),
                cost,
                // A face that leaves a line out prints only the rest in its rules box.
                mode: (candidate.text.is_some()).then_some(ModeDisplay::Chooser),
                declared_x: None,
            },
        ))
    }

    /// The plate of an activated ability whose choice has current rules text.
    #[must_use]
    pub fn activation_choice_face(&self, object: &ObjectView, rules: &str) -> Option<FaceId> {
        let source = self.activation_choice_source(object)?;
        self.custom_plate(source, (false, true), rules, None)
    }

    /// The plate of a waiting triggered ability whose words its card does not print, over the
    /// picture of its card `name` as `printing` shows it.
    #[must_use]
    pub fn trigger_choice_face(
        &self,
        name: &str,
        printing: Option<PrintingIx>,
        rules: &str,
    ) -> Option<FaceId> {
        let source = self.ability_source(name, printing)?;
        self.custom_plate(source, (true, false), rules, None)
    }

    fn activation_choice_source(&self, object: &ObjectView) -> Option<FaceId> {
        self.ability_source(object.name.as_deref()?, object.printing)
    }

    fn text_face(&self, base: FaceId, changed: Changed<'_>) -> Option<FaceId> {
        self.changed_faces
            .iter()
            .find(|entry| {
                entry.base == base
                    && entry.name.as_deref() == changed.name
                    && entry.type_line.as_deref() == changed.type_line
                    && entry.text.as_deref() == changed.rules
                    && entry.cost.as_deref() == changed.cost
                    && entry.mode == changed.mode
                    && entry.declared_x == changed.declared_x
            })
            .map(|entry| entry.face)
    }

    fn add_text_face(&mut self, base: FaceId, changed: Changed<'_>) -> bool {
        let Changed {
            name,
            type_line,
            rules,
            cost,
            mode,
            declared_x,
        } = changed;
        if self.text_face(base, changed).is_some() {
            return false;
        }
        let Some(id) = self.next_id() else {
            return false;
        };
        let Some(mut printed) = self.faces.get(usize::from(base.0)).cloned() else {
            return false;
        };
        if let Some(name) = name {
            printed.title = Some(name.to_owned());
        }
        if let Some(type_line) = type_line
            && printed.text.type_line != type_line
        {
            let current = type_line.to_owned();
            printed.printed_type_line =
                Some(std::mem::replace(&mut printed.text.type_line, current));
        }
        if let Some(rules) = rules {
            // The view supplies the announced instructions. Keep the whole printed list
            // alongside them for the stack. Spree prints a plus sign instead of a bullet.
            // A spell not cast with a keyword of its own says its printed lines but that one's.
            let stack_modes = mode == Some(ModeDisplay::Announced)
                && (printed.text.rules.as_deref())
                    .is_some_and(|text| has_modes(text) || leaves_out_lines(text, rules));
            if !stack_modes {
                printed.text.rules = Some(rules.to_owned());
            }
            if stack_modes || mode == Some(ModeDisplay::Chooser) {
                printed.mode = Some(rules.to_owned());
            }
        }
        if mode == Some(ModeDisplay::Unsolved) {
            printed.mode = printed.text.rules.as_deref().map(unsolved_rules);
        }
        if let Some(cost) = cost
            && printed.text.mana_cost.as_deref() != Some(cost)
        {
            printed.printed_cost = Some(printed.text.mana_cost.take().unwrap_or_default());
            printed.text.mana_cost = Some(cost.to_owned());
        }
        printed.declared_x = declared_x;
        self.faces.push(printed);
        self.changed_faces.push(ChangedFace {
            base,
            name: name.map(str::to_owned),
            type_line: type_line.map(str::to_owned),
            text: rules.map(str::to_owned),
            cost: cost.map(str::to_owned),
            mode,
            declared_x,
            face: id,
        });
        true
    }

    pub(super) fn next_id(&self) -> Option<FaceId> {
        u16::try_from(self.faces.len()).ok().map(FaceId)
    }

    /// Appends the faces of `records` (cards, tokens, their ability plates, printings and
    /// printing plates) without changing any [`FaceId`] already in the list. Returns whether
    /// any new face was appended.
    pub fn extend_records(&mut self, records: &CardRecords) -> bool {
        let before = self.faces.len();
        for (asked, entry) in &records.cards {
            self.add_entry(asked, entry, false);
        }
        for (asked, entry) in &records.tokens {
            self.add_entry(asked, entry, true);
        }
        self.add_plates_from(before);
        // Printing faces come last, each with a copy of its card's plates over its own
        // picture, so that an ability is drawn with the printing its source object shows.
        let mut added_printings = Vec::new();
        for (&ix, entry) in &records.printings {
            if self.printings.contains_key(&ix) {
                continue;
            }
            if let Some(printed) = self.add_printing(ix, entry) {
                added_printings.push((ix, printed));
            }
        }
        self.add_printing_plates_for(&added_printings);
        self.faces.len() > before
    }
}

impl Faces {
    /// Appends the faces of `records` to the match's list, keeping every existing face's
    /// [`FaceId`] and uploaded board- and full-size layers. [`Self::number`] stays the same so
    /// the host grows its face arrays around the faces already uploaded (`extend_faces`) rather
    /// than rebuilding them from placeholders. If the list is still empty, starts a new list
    /// instead.
    pub fn extend_records(&mut self, records: &CardRecords) {
        if self.list.faces.is_empty() {
            self.replace(FaceList::from_records(records));
            return;
        }
        if self.list.extend_records(records) {
            let count = self.list.faces.len();
            self.board.resize(count, None);
            self.full.resize(count, None);
            self.asked.resize(count, false);
        }
    }

    /// Registers any text-changed card face or custom-text ability plate in `view`. New faces
    /// are appended with no layer yet, and every face listed before keeps its layers: the host
    /// sees the longer list, prepares only the new faces and grows its arrays around the faces
    /// already uploaded. [`Self::number`] stays the same, because a new number would tell the
    /// host to make its arrays again from placeholders, and every card on the table would show
    /// its placeholder until its face was prepared again.
    pub fn sync_view(&mut self, view: &PlayerView, words: &Words) {
        if self.list.sync_view(view, words) {
            let count = self.list.faces.len();
            self.board.resize(count, None);
            self.full.resize(count, None);
            self.asked.resize(count, false);
        }
    }
}
