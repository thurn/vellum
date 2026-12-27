//! Adventure card face metadata and registration for cards whose card-store layout is
//! `adventure`, which Omen cards share.
//!
//! Both halves of an Adventure card share one printed card and one Scryfall scan, so both lookups
//! (the permanent's name and the Adventure spell's name) carry the same combined printed faces.
//! Each lookup records which box is active ([`AdventureBox`]) so the drawn frame can highlight
//! the active Adventure box and the table can mark an Adventure spell on the stack without
//! matching card names.

use kit_ui::input::FaceId;
use vellum_protocol::card_records::CardEntry;
use vellum_protocol::protocol::ObjectView;

use super::{FaceList, ListedFace, PrintedText, printed_text};

/// Which box of an Adventure card's combined frame a [`ListedFace`] represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdventureBox {
    /// The whole card outside the stack.
    Permanent,
    /// The permanent spell on the stack, with its Adventure box dimmed.
    PermanentSpell,
    /// The Adventure spell face (cast as an Adventure on the stack, or chosen in a cast prompt).
    Adventure,
}

/// The secondary Adventure face carried alongside the permanent face on a card whose card-store
/// layout is `adventure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdventureFace {
    /// The Adventure spell's printed name, such as `"Petty Theft"` or `"Stomp"`.
    pub name: String,
    /// The Adventure spell's colors as the card store gives them (`W`, `U`, `B`, `R`, `G`).
    pub colors: Vec<String>,
    /// The Adventure spell's printed mana cost, type line and rules text.
    pub text: PrintedText,
    /// Which box of the combined frame is active for this lookup.
    pub active: AdventureBox,
}

impl ListedFace {
    /// Which box of an Adventure card is active for this face, or `None` for other layouts.
    #[must_use]
    pub fn adventure_box(&self) -> Option<AdventureBox> {
        self.adventure.as_ref().map(|adventure| adventure.active)
    }

    /// Whether this face represents the Adventure spell half of an Adventure card.
    #[must_use]
    pub fn is_adventure_active(&self) -> bool {
        self.adventure_box() == Some(AdventureBox::Adventure)
    }

    /// Whether this is the whole card of an Adventure card, with either half active, and not an
    /// Omen card, which the card store lays out as one.
    #[must_use]
    pub fn is_adventure_card(&self) -> bool {
        self.adventure
            .as_ref()
            .is_some_and(|spell| !spell.text.type_line.contains("Omen"))
    }

    /// Whether this face represents the Omen spell half of an Omen card, which the card store
    /// lays out as an Adventure card and only the type line of its spell tells apart.
    #[must_use]
    pub fn is_omen_active(&self) -> bool {
        self.adventure.as_ref().is_some_and(|spell| {
            spell.active == AdventureBox::Adventure
                && (spell.text.type_line.split_whitespace()).any(|word| word == "Omen")
        })
    }
}

/// Builds the [`AdventureFace`] carried on an Adventure card's faces, if `entry` has layout
/// `adventure` and at least two printed faces.
pub(super) fn entry_adventure(
    entry: &CardEntry,
    token: bool,
    active: AdventureBox,
) -> Option<AdventureFace> {
    if entry.layout != "adventure" || entry.faces.len() < 2 {
        return None;
    }
    let adventure = &entry.faces[1];
    let (_, mut text) = printed_text(adventure, token);
    // Arena leaves out the reminder that every Adventure and Omen ends with, so that the spell's
    // own words fill the box (`iRr-GeSF0lI` 52:46, `LegP5lqmrmY` 38:46).
    if let Some(rules) = text.rules.as_mut()
        && let Some(at) = rules.find("(Then ")
    {
        rules.truncate(at);
        rules.truncate(rules.trim_end().len());
    }
    Some(AdventureFace {
        name: adventure.name.clone(),
        colors: adventure.colors.clone(),
        text,
        active,
    })
}

impl FaceList {
    /// Arena dims the Adventure box only while the permanent is a spell (`iRr-GeSF0lI` 52:46).
    /// Keep the ordinary face for other copies in hand and for the permanent once it resolves.
    pub(super) fn add_permanent_spell(&mut self, base: FaceId) -> Option<FaceId> {
        if self.permanent_spells.contains_key(&base) {
            return None;
        }
        let face = self.get(base)?;
        if face.adventure_box() != Some(AdventureBox::Permanent) || !face.is_adventure_card() {
            return None;
        }
        let mut spell = face.clone();
        spell.adventure.as_mut()?.active = AdventureBox::PermanentSpell;
        let id = self.next_id()?;
        self.faces.push(spell);
        self.permanent_spells.insert(base, id);
        Some(id)
    }

    /// The stack picture of a card cast as its permanent, or its ordinary picture.
    pub(super) fn stack_face(&self, base: FaceId) -> FaceId {
        self.permanent_spells.get(&base).copied().unwrap_or(base)
    }

    /// Lists both faces of an `adventure` card as combined frames sharing the permanent's scan,
    /// one with [`AdventureBox::Permanent`] active and one with [`AdventureBox::Adventure`] active.
    pub(super) fn add_adventure_entry(&mut self, asked: &str, entry: &CardEntry, token: bool) {
        let permanent = &entry.faces[0];
        let adventure = &entry.faces[1];
        let (printed, text) = printed_text(permanent, token);
        let perm_adventure = entry_adventure(entry, token, AdventureBox::Permanent);
        let mut perm_names = vec![permanent.name.clone(), entry.name.clone()];
        if asked != adventure.name {
            perm_names.push(asked.to_owned());
        }
        let perm_id = self.add(
            &permanent.images.large,
            perm_names,
            &permanent.colors,
            printed,
            text.clone(),
        );
        if self.faces[usize::from(perm_id.0)].adventure.is_none() {
            self.faces[usize::from(perm_id.0)].adventure = perm_adventure;
        }

        let adv_id = self.find(&adventure.name).unwrap_or_else(|| {
            let id = FaceId(u16::try_from(self.faces.len()).expect("a match has under 2^16 faces"));
            self.faces.push(ListedFace {
                image: permanent.images.large.clone(),
                // Keep the permanent's name first so the drawn frame's top bar and placeholders
                // title the card with its permanent name, matching Arena's full Adventure card.
                names: vec![permanent.name.clone(), adventure.name.clone()],
                colors: permanent.colors.clone(),
                printed: None,
                text,
                plate: None,
                printed_cost: None,
                printed_type_line: None,
                title: None,
                mode: None,
                declared_x: None,
                adventure: entry_adventure(entry, token, AdventureBox::Adventure),
                half: false,
                split: None,
            });
            self.name_face(&adventure.name, id);
            id
        });

        if !token {
            let ids = vec![perm_id, adv_id];
            for name in [asked, entry.name.as_str()] {
                self.cards
                    .entry(name.to_owned())
                    .or_insert_with(|| ids.clone());
            }
        }
    }

    /// The face that casting `face` of `object` shows in the chooser, one half alone for an
    /// Adventure or Omen card, and the type line an effect gives the object if that is its face.
    pub(super) fn cast_choice_base<'a>(
        &self,
        object: &'a ObjectView,
        face: u8,
    ) -> Option<(FaceId, Option<&'a str>)> {
        let base = self.face_of(object.name.as_deref()?, face)?;
        let type_line = object
            .type_line
            .as_deref()
            .filter(|_| self.find_printed_object(object) == Some(base));
        Some((self.half(base).unwrap_or(base), type_line))
    }

    /// The face that shows alone the active half of the Adventure or Omen card face `base`.
    pub(super) fn half(&self, base: FaceId) -> Option<FaceId> {
        self.halves.get(&base).copied()
    }

    /// Lists the face that shows alone the active half of `base`, if `base` is an Adventure or
    /// Omen card's and its half is not listed yet. The chooser of ways to cast the card shows
    /// each half as a card of its own over the same picture (`SsXhLYvN2gk` 43:19.2).
    pub(super) fn add_half(&mut self, base: FaceId) -> bool {
        if self.halves.contains_key(&base) || self.faces.len() > usize::from(u16::MAX) {
            return false;
        }
        let Some(mut face) = self.faces.get(usize::from(base.0)).cloned() else {
            return false;
        };
        let Some(spell) = face.adventure.take() else {
            return false;
        };
        if spell.active == AdventureBox::Adventure {
            face.names = vec![spell.name];
            face.colors = spell.colors;
            face.text = spell.text;
            face.printed = None;
        }
        face.half = true;
        let id = FaceId(u16::try_from(self.faces.len()).expect("checked above"));
        self.faces.push(face);
        self.halves.insert(base, id);
        true
    }
}
