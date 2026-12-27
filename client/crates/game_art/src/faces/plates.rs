//! The plate faces: an ability on the stack, or one offered in a prompt, is drawn as its
//! source's picture wearing a plate that says the ability.
//!
//! A card in a deck with Secret Lair printings (`data/deck-printings.csv`) shows one of them
//! (`ObjectView::printing`), so its abilities wear their plates over that printing's picture:
//! a Dandân drawn as the koi printing puts its trigger on the stack with the koi's art, not the
//! card's ordinary art.

use std::borrow::Cow;

use kit_ui::input::FaceId;
use vellum_protocol::card_records::PrintingIx;
use vellum_protocol::protocol::{
    PlayerView, reconfigure_choices, reconfigure_words, special_action_words,
};

use super::{AbilityKind, FaceList, ListedFace, Plate, STACK_RULES_SIZE, says_ability};

impl FaceList {
    /// Lists a plate face for each paragraph of each face's rules text that says a triggered
    /// or an activated ability.
    pub fn add_plates(&mut self) {
        self.add_plates_from(0);
    }

    /// Lists a plate face for each paragraph of each face in `from..` whose rules text says a
    /// triggered or an activated ability.
    pub(super) fn add_plates_from(&mut self, from: usize) {
        let sources = self.faces.len();
        for at in from..sources {
            if self.faces[at].is_adventure_active() {
                continue;
            }
            let source = FaceId(u16::try_from(at).expect("a match has under 2^16 faces"));
            let Some(rules) = self.faces[at].text.rules.clone() else {
                continue;
            };
            if let Some(action) = rules.lines().find_map(special_action_words) {
                self.push_action_plate(source, action.to_owned());
            }
            for triggered in [true, false] {
                let mut nth = 0_u8;
                for paragraph in rules.lines() {
                    if !says_ability(paragraph, triggered) {
                        continue;
                    }
                    let face = self.faces[at].clone();
                    let plate = |rules: &str| Plate {
                        source,
                        ability: AbilityKind::on_stack(triggered),
                        choice: false,
                        scroll: false,
                        rules_size: STACK_RULES_SIZE,
                        rules: rules.to_owned(),
                        title: None,
                        numeral: None,
                    };
                    // One paragraph says both of reconfigure's abilities.
                    if let Some(words) = reconfigure_words(paragraph).filter(|_| !triggered) {
                        for choice in reconfigure_choices(words) {
                            self.push_plate(face.clone(), plate(words), Some(choice), nth);
                            nth = nth.saturating_add(1);
                        }
                        continue;
                    }
                    self.push_plate(face, plate(&without_reminder(paragraph)), None, nth);
                    let Some(next) = nth.checked_add(1) else {
                        break;
                    };
                    nth = next;
                }
            }
        }
    }

    /// Lists a plate face for each plate of the ordinary face of each printing in `printings`,
    /// over that printing's picture. The plates copy the ordinary face's paragraphs, so a
    /// printing's abilities are numbered (`StackItem::Ability`'s `nth`) as the card's are even
    /// where the printing's own text is worded or broken into lines differently.
    pub(super) fn add_printing_plates_for(&mut self, printings: &[(PrintingIx, FaceId)]) {
        for &(_, printed) in printings {
            let Some(name) = self.faces[usize::from(printed.0)].names.first() else {
                continue;
            };
            let Some(ordinary) = self.find(name) else {
                continue;
            };
            if let Some(plate) = (self.action_plates.get(&ordinary))
                .and_then(|plate| self.faces[usize::from(plate.0)].plate.clone())
            {
                self.push_action_plate(printed, plate.rules);
            }
            let plates: Vec<((bool, u8), FaceId)> = (self.plates.iter())
                .filter(|&(&(source, ..), _)| source == ordinary)
                .map(|(&(_, triggered, nth), &face)| ((triggered, nth), face))
                .collect();
            for ((triggered, nth), plate) in plates {
                let Some(plate) = self.faces[usize::from(plate.0)].plate.clone() else {
                    continue;
                };
                let choice = (self.choice_plates.get(&(ordinary, nth)))
                    .filter(|_| !triggered)
                    .and_then(|choice| self.faces[usize::from(choice.0)].plate.as_ref())
                    .map(|choice| choice.rules.clone());
                let face = self.faces[usize::from(printed.0)].clone();
                let plate = Plate {
                    source: printed,
                    ..plate
                };
                self.push_plate(face, plate, choice, nth);
            }
        }
    }

    /// Makes the plate of each level bar of each Class in `view` say the bar's whole level
    /// section: the bar's paragraph and the paragraphs up to the next bar, which say what the
    /// level gives, as the level chooser and the bar's ability on the stack show it. The
    /// session says which paragraphs are bars (`ObjectView::class_bars`); a plate listed when
    /// the match loaded says the bar's paragraph alone. Returns whether any face was added.
    pub(super) fn add_class_sections(&mut self, view: &PlayerView) -> bool {
        let mut added = false;
        for object in view.objects.iter().filter(|o| !o.class_bars.is_empty()) {
            let Some(name) = object.name.as_deref() else {
                continue;
            };
            // The paragraphs are the ordinary face's, as a printing's copied plates are.
            let (Some(source), Some(ordinary)) =
                (self.ability_source(name, object.printing), self.find(name))
            else {
                continue;
            };
            for (at, bar) in object.class_bars.iter().enumerate() {
                if self.class_sections.contains(&(source, bar.nth)) {
                    continue;
                }
                let next = object.class_bars.get(at + 1).map(|bar| bar.nth);
                let Some(rules) = self.level_section(ordinary, bar.nth, next) else {
                    continue;
                };
                if self.faces.len() + 2 > usize::from(u16::MAX) {
                    return added;
                }
                let face = self.faces[usize::from(source.0)].clone();
                let plate = Plate {
                    source,
                    ability: AbilityKind::Activated,
                    choice: false,
                    scroll: false,
                    rules_size: STACK_RULES_SIZE,
                    rules,
                    title: None,
                    numeral: None,
                };
                self.push_plate(face, plate, None, bar.nth);
                self.class_sections.push((source, bar.nth));
                added = true;
            }
        }
        added
    }

    /// The paragraphs of `face`'s rules text from the `bar`th paragraph that says an activated
    /// ability up to the `next`th, or to the end without a next bar, a line each.
    fn level_section(&self, face: FaceId, bar: u8, next: Option<u8>) -> Option<String> {
        let rules = self.faces.get(usize::from(face.0))?.text.rules.as_deref()?;
        let mut activated = 0_u8;
        let mut section: Option<String> = None;
        for paragraph in rules.lines() {
            if says_ability(paragraph, false) {
                let nth = activated;
                activated = activated.saturating_add(1);
                if Some(nth) == next {
                    break;
                }
                if nth == bar {
                    section = Some(paragraph.to_owned());
                    continue;
                }
            }
            if let Some(section) = section.as_mut() {
                section.push('\n');
                section.push_str(paragraph);
            }
        }
        section
    }

    /// Lists the plate of the special action that `rules` says, over the picture of `source`.
    fn push_action_plate(&mut self, source: FaceId, rules: String) {
        let id = FaceId(u16::try_from(self.faces.len()).expect("a match has under 2^16 faces"));
        let plate = Plate {
            source,
            ability: AbilityKind::Activated,
            choice: true,
            scroll: false,
            rules_size: STACK_RULES_SIZE,
            rules,
            title: None,
            numeral: None,
        };
        let face = self.faces[usize::from(source.0)].clone();
        self.faces.push(plated(face, plate));
        self.action_plates.insert(source, id);
    }

    /// Lists `plate` over the picture of `face` as the `nth` ability of its kind of the plate's
    /// source, with a second, centered plate for the mode chooser when it is an activated one,
    /// which says `choice_rules` where its words are not the plate's.
    fn push_plate(
        &mut self,
        face: ListedFace,
        plate: Plate,
        choice_rules: Option<String>,
        nth: u8,
    ) {
        let next = |faces: &Vec<ListedFace>| {
            FaceId(u16::try_from(faces.len()).expect("a match has under 2^16 faces"))
        };
        let (source, triggered) = (plate.source, plate.ability == AbilityKind::Triggered);
        // Reconfigure's two abilities say the same words on the stack, so they share a face.
        let same = choice_rules.as_ref().and_then(|_| {
            (self.plates.iter())
                .filter(|&(&(of, kind, _), _)| (of, kind) == (source, triggered))
                .map(|(_, &id)| id)
                .find(|id| self.faces[usize::from(id.0)].plate.as_ref() == Some(&plate))
        });
        let ability = plated(face, plate);
        let choice = (!triggered).then(|| {
            let mut choice = ability.clone();
            let plate = choice.plate.as_mut().expect("the ability has a plate");
            plate.choice = true;
            if let Some(rules) = choice_rules {
                plate.rules = rules;
            }
            choice
        });
        let id = same.unwrap_or_else(|| {
            let id = next(&self.faces);
            self.faces.push(ability);
            id
        });
        if let Some(choice) = choice {
            self.choice_plates.insert((source, nth), next(&self.faces));
            self.faces.push(choice);
        }
        self.plates.insert((source, triggered, nth), id);
    }

    /// The face whose picture the abilities of the card named `name` wear: the face of
    /// `printing`, the printing its source object shows, when the match lists it, and else the
    /// card's ordinary face. Allocates nothing.
    #[must_use]
    pub fn ability_source(&self, name: &str, printing: Option<PrintingIx>) -> Option<FaceId> {
        if name.is_empty() {
            return self.face_down_source();
        }
        (printing.and_then(|ix| self.printing(ix))).or_else(|| self.find(name))
    }

    /// The plate face of the ability of the face named `name`, shown as `printing`, that is the
    /// `nth` triggered (or activated) ability its rules text says, as `StackItem::Ability`
    /// names it. Allocates nothing.
    #[must_use]
    pub fn plate(
        &self,
        name: &str,
        printing: Option<PrintingIx>,
        triggered: bool,
        nth: u8,
    ) -> Option<FaceId> {
        let source = self.ability_source(name, printing)?;
        self.plates.get(&(source, triggered, nth)).copied()
    }

    /// The face an ability on the stack is drawn with, as `StackItem::Ability` names it, where
    /// `printing` is the printing its source object shows (`PlayerView::ability_printing`):
    /// its plate face, when its words are a paragraph of its source's printed text (it has no
    /// `text` of its own) and the source has a plate for it, and otherwise the face of its
    /// source. `numeral` is the number on the picture of speed's ability. A delayed trigger that a loyalty ability's paragraph creates has no `text` and
    /// no plate. The table draws the ability with this face and the client asks for the same
    /// face at full size (`read_whole`), so the two cannot disagree. Allocates nothing.
    #[must_use]
    pub fn ability_face(
        &self,
        name: &str,
        printing: Option<PrintingIx>,
        triggered: bool,
        nth: u8,
        (text, numeral): (Option<&str>, Option<u8>),
    ) -> Option<FaceId> {
        let source = self.ability_source(name, printing)?;
        if let Some(rules) = text {
            return self
                .find_custom_plate(source, triggered, rules, numeral)
                .or(Some(source));
        }
        self.plates
            .get(&(source, triggered, nth))
            .copied()
            .or(Some(source))
    }

    /// The centered plate of an activated ability read in the mode chooser, over the picture
    /// of `printing` when its source shows one, or that of its special action from the hand, which
    /// is no printed activated ability.
    #[must_use]
    pub fn choice_plate(
        &self,
        name: &str,
        printing: Option<PrintingIx>,
        nth: u8,
    ) -> Option<FaceId> {
        let source = self.ability_source(name, printing)?;
        (self.choice_plates.get(&(source, nth)))
            .or_else(|| self.action_plates.get(&source))
            .copied()
    }

    /// The scroll of the Saga named `name`, over the picture of `printing` when its permanent
    /// shows one (`Plate::scroll`). `None` until [`Self::sync_view`] has seen one of its chapter
    /// abilities on the stack. Allocates nothing.
    #[must_use]
    pub fn scroll(&self, name: &str, printing: Option<PrintingIx>) -> Option<FaceId> {
        let source = self.ability_source(name, printing)?;
        (self.scrolls.iter())
            .find(|(saga, _)| *saga == source)
            .map(|(_, scroll)| *scroll)
    }

    /// Lists the scroll of the Saga whose picture is `source`. Returns whether it was new.
    pub(super) fn add_scroll(&mut self, source: FaceId) -> bool {
        if self.scrolls.iter().any(|(saga, _)| *saga == source) {
            return false;
        }
        let (Ok(id), Some(face)) = (
            u16::try_from(self.faces.len()),
            self.faces.get(usize::from(source.0)).cloned(),
        ) else {
            return false;
        };
        self.faces.push(ListedFace {
            names: Vec::new(),
            printed: None,
            plate: Some(Plate {
                source,
                ability: AbilityKind::Triggered,
                choice: false,
                scroll: true,
                rules_size: STACK_RULES_SIZE,
                rules: String::new(),
                title: None,
                numeral: None,
            }),
            ..face
        });
        self.scrolls.push((source, FaceId(id)));
        true
    }
}

/// The words of `paragraph`, which says an ability, without its reminder text. Arena's plates leave
/// it out, of a keyword ("Swampcycling {1}", `3sEoP_s4DQE` 16:51.0; "Eternalize {2}{G}{G}",
/// `Qy_lGXCxs2w` 29:15.0; "Equip {3}") and of any other ability (Glorybringer's exert,
/// `3sEoP_s4DQE` 26:22.5), on the stack and in the chooser (`ESfG6j5tDn8` 27:06.5). The inspected
/// card still prints it. A paragraph that is all reminder text, as a basic land's is, stays.
pub(super) fn without_reminder(paragraph: &str) -> Cow<'_, str> {
    let mut words = Cow::Borrowed(paragraph);
    while let Some(from) = words.find(" (")
        && let Some(length) = words[from..].find(')')
    {
        let rest = &words[from + length + 1..];
        words = Cow::Owned(format!("{}{rest}", &words[..from]));
    }
    words
}

/// `face` with `plate` over it, which no card's name finds.
fn plated(face: ListedFace, plate: Plate) -> ListedFace {
    let split = (face.split.as_ref()).map(|split| split.of_ability(&plate.rules));
    ListedFace {
        image: face.image,
        names: Vec::new(),
        colors: face.colors,
        printed: None,
        text: face.text,
        plate: Some(plate),
        printed_cost: None,
        printed_type_line: None,
        title: None,
        mode: None,
        declared_x: None,
        adventure: None,
        half: false,
        split,
    }
}
