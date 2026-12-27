//! The faces of a split card, which prints two halves on one scan. A Room and an ordinary split
//! card print both halves lying on their side, one above the other. A card with aftermath prints
//! the half cast from the hand upright, above the other lying on its side.
//!
//! The table, the hand and the other zones show the whole scan. The stack and the chooser of ways
//! to cast the card show one half alone and upright, as MTG Arena does (`0f6xcsv1cA8` 16:27 to
//! 16:34, `E5Hzcz9AWLk` 11:46.5), and so does the card in the hand fan that may be cast from the
//! graveyard only for its aftermath (`E5Hzcz9AWLk` 11:50.5). The asset workers make each half from
//! the scan (`vellum_assets::frame::split`). So the name of a half finds its half's face, and the
//! full name finds the whole card. A record names a split card after one half in every zone, so
//! the record says which to show ([`FaceList::half_shown`], [`FaceList::find_in`]).

use kit_ui::input::FaceId;
use vellum_protocol::card_records::CardEntry;
use vellum_protocol::protocol::{DoorSide, ObjectView, ZoneName};

use super::plates::without_reminder;
use super::{FaceList, ListedFace, PrintedText, printed_text};

/// How a split card's scan prints its halves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitPrint {
    /// Both lie on their side: the left half below the right one.
    Sideways,
    /// The left half stands upright above the right one, which has aftermath and lies on its
    /// side.
    Aftermath,
}

/// How much of a split card a face shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitFace {
    /// The whole card, with what each half prints, the left one first.
    Whole(SplitPrint, Box<[SplitHalf; 2]>),
    /// The left or the right half alone, upright.
    Half(SplitPrint, DoorSide),
}

/// What one half of a split card prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitHalf {
    pub name: String,
    pub colors: Vec<String>,
    pub text: PrintedText,
}

/// Whether `entry` is a split card with two halves.
pub(super) fn is_split(entry: &CardEntry) -> bool {
    entry.layout == "split" && entry.faces.len() == 2
}

impl SplitPrint {
    fn of(entry: &CardEntry) -> Self {
        let rules = entry.faces[1].oracle_text.as_deref().unwrap_or("");
        if rules.starts_with("Aftermath") {
            Self::Aftermath
        } else {
            Self::Sideways
        }
    }
}

impl SplitFace {
    /// The picture that a plate for the ability whose words are `rules` covers: its half.
    pub(super) fn of_ability(&self, rules: &str) -> Self {
        match self {
            Self::Whole(print, halves) => {
                let left = halves[0].text.rules.as_deref().unwrap_or("");
                let side = if (left.lines())
                    .any(|line| line == rules || without_reminder(line) == rules)
                {
                    DoorSide::Left
                } else {
                    DoorSide::Right
                };
                Self::Half(*print, side)
            }
            half @ Self::Half(..) => half.clone(),
        }
    }
}

impl FaceList {
    /// Lists the whole card and each half of the split card `entry`.
    pub(super) fn add_split_entry(&mut self, asked: &str, entry: &CardEntry) {
        let print = SplitPrint::of(entry);
        let halves = [0, 1].map(|at| {
            let face = &entry.faces[at];
            SplitHalf {
                name: face.name.clone(),
                colors: face.colors.clone(),
                text: printed_text(face, false).1,
            }
        });
        let mut names = vec![entry.name.clone()];
        if halves.iter().all(|half| half.name != asked) {
            names.push(asked.to_owned());
        }
        let mut colors = halves[0].colors.clone();
        for color in &halves[1].colors {
            if !colors.contains(color) {
                colors.push(color.clone());
            }
        }
        // A Room with both doors unlocked has the abilities of both halves, the left one's
        // first, and an ability is numbered among all of them.
        let rules = halves
            .iter()
            .filter_map(|half| half.text.rules.as_deref())
            .collect::<Vec<_>>()
            .join("\n");
        let text = PrintedText {
            // The upright half of a card with aftermath prints its cost where any card does.
            mana_cost: (halves[0].text.mana_cost.clone())
                .filter(|_| print == SplitPrint::Aftermath),
            rules: Some(rules),
            ..halves[0].text.clone()
        };
        let image = &entry.faces[0].images.large;
        let whole = self.add(image, names, &colors, None, text);
        if self.faces[usize::from(whole.0)].split.is_some() {
            return;
        }
        let template = self.faces[usize::from(whole.0)].clone();
        self.faces[usize::from(whole.0)].split =
            Some(SplitFace::Whole(print, Box::new(halves.clone())));
        let mut ids: Vec<FaceId> = halves
            .into_iter()
            .zip([DoorSide::Left, DoorSide::Right])
            .map(|(half, side)| {
                let id =
                    FaceId(u16::try_from(self.faces.len()).expect("a match has under 2^16 faces"));
                self.name_face(&half.name, id);
                self.faces.push(ListedFace {
                    names: vec![half.name],
                    colors: half.colors,
                    text: half.text,
                    split: Some(SplitFace::Half(print, side)),
                    ..template.clone()
                });
                self.wholes.push((id, whole));
                id
            })
            .collect();
        // The third way to cast a card with fuse is both halves at once.
        ids.push(whole);
        let [left, right] = &entry.faces[..] else {
            unreachable!("a split card has two halves")
        };
        for name in [asked, &entry.name, &left.name, &right.name] {
            self.cards
                .entry(name.to_owned())
                .or_insert_with(|| ids.clone());
        }
    }

    /// Registers the declared `x` on each half of the split card `object` that costs {X}. A spell
    /// may have X announced and resolve in one update, and the card's record in that update no
    /// longer says which half was cast. Returns whether any face was added.
    pub(super) fn sync_split_x(&mut self, object: &ObjectView, x: u64) -> bool {
        let halves = (object.printed_name())
            .and_then(|name| self.cards.get(name))
            .cloned()
            .unwrap_or_default();
        let mut added = false;
        for half in halves {
            let face = &self.faces[usize::from(half.0)];
            let costs_x = (face.text.mana_cost.as_deref()).is_some_and(|cost| cost.contains("{X}"));
            if costs_x && matches!(face.split, Some(SplitFace::Half(..))) {
                let mut spell = object.clone();
                spell.zone = ZoneName::Stack;
                spell.name = face.names.first().cloned();
                added |= self.sync_object_face(&spell, Some(x));
            }
        }
        added
    }

    /// The half that `object` shows alone where that is not said by its name and zone or its card
    /// has a printing of its own: a split card on the stack is the half that was cast, and one
    /// that may be cast from the graveyard only for its aftermath is the half with aftermath.
    /// Allocates nothing.
    #[must_use]
    pub fn half_shown(&self, object: &ObjectView) -> Option<FaceId> {
        let name = object.printed_name()?;
        let half = match object.zone {
            ZoneName::Stack => self.find(name),
            ZoneName::Graveyard if object.only_aftermath => self.face_of(name, 1),
            _ => None,
        }?;
        matches!(self.get(half)?.split, Some(SplitFace::Half(..))).then_some(half)
    }

    /// The face that shows the card named `name` in `zone`. A record names a split card after one
    /// half, the left one or a Room's with an unlocked door, but only a spell on the stack is one half
    /// alone. Allocates nothing.
    #[must_use]
    pub fn find_in(&self, zone: ZoneName, name: &str) -> Option<FaceId> {
        let face = self.find(name)?;
        Some(if zone == ZoneName::Stack {
            self.stack_face(face)
        } else {
            self.whole_split(face)
        })
    }

    /// The face that shows the whole of the split card that `face` is a half of, and any other face
    /// itself.
    fn whole_split(&self, face: FaceId) -> FaceId {
        (self.wholes.iter())
            .find(|(half, _)| *half == face)
            .map_or(face, |(_, whole)| *whole)
    }
}
