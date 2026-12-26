//! The faces of a Room, a split card whose scan is upright with its two halves lying on their
//! side, one above the other.
//!
//! The table, the hand and the other zones show the whole scan. The stack and the chooser of ways
//! to cast the card show one half alone and upright, as MTG Arena does (`0f6xcsv1cA8` 16:27 to
//! 16:34): the asset workers cut it from the scan (`vellum_assets::frame::door_over`). So the
//! name of a half finds its half's face, and the full name finds the whole card. A record names a
//! Room after one half in every zone, so the zone says which to show ([`FaceList::find_in`]).

use kit_ui::input::FaceId;
use vellum_protocol::card_records::CardEntry;
use vellum_protocol::protocol::{DoorSide, ZoneName};

use super::{FaceList, ListedFace, PrintedText, printed_text};

/// How much of a Room a face shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomFace {
    /// The whole card, with what each half prints, the left one first.
    Whole(Box<[RoomHalf; 2]>),
    /// The half with this door alone, upright.
    Half(DoorSide),
}

/// What one half of a Room prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomHalf {
    pub name: String,
    pub colors: Vec<String>,
    pub text: PrintedText,
}

/// Whether `entry` is a Room: a split card whose halves both say so in their type line.
pub(super) fn is_room(entry: &CardEntry) -> bool {
    entry.layout == "split"
        && entry.faces.len() == 2
        && (entry.faces.iter()).all(|face| face.type_line.split(' ').any(|word| word == "Room"))
}

impl RoomFace {
    /// The picture that a plate for the ability whose words are `rules` covers: its half.
    pub(super) fn of_ability(&self, rules: &str) -> Self {
        match self {
            Self::Whole(halves) => {
                let left = halves[0].text.rules.as_deref().unwrap_or("");
                Self::Half(if left.lines().any(|line| line == rules) {
                    DoorSide::Left
                } else {
                    DoorSide::Right
                })
            }
            half @ Self::Half(_) => half.clone(),
        }
    }
}

impl FaceList {
    /// Lists the whole card and each half of the Room `entry`.
    pub(super) fn add_room_entry(&mut self, asked: &str, entry: &CardEntry) {
        let halves = [0, 1].map(|at| {
            let face = &entry.faces[at];
            RoomHalf {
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
            mana_cost: None,
            rules: Some(rules),
            ..halves[0].text.clone()
        };
        let image = &entry.faces[0].images.large;
        let whole = self.add(image, names, &colors, None, text);
        if self.faces[usize::from(whole.0)].room.is_some() {
            return;
        }
        let template = self.faces[usize::from(whole.0)].clone();
        self.faces[usize::from(whole.0)].room = Some(RoomFace::Whole(Box::new(halves.clone())));
        let ids: Vec<FaceId> = halves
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
                    room: Some(RoomFace::Half(side)),
                    ..template.clone()
                });
                self.wholes.push((id, whole));
                id
            })
            .collect();
        let [left, right] = &entry.faces[..] else {
            unreachable!("a Room has two halves")
        };
        for name in [asked, &entry.name, &left.name, &right.name] {
            self.cards
                .entry(name.to_owned())
                .or_insert_with(|| ids.clone());
        }
    }

    /// The face that shows the card named `name` in `zone`. A record names a Room after one half,
    /// the left one or those with an unlocked door, but only a spell on the stack is one half
    /// alone. Allocates nothing.
    #[must_use]
    pub fn find_in(&self, zone: ZoneName, name: &str) -> Option<FaceId> {
        let face = self.find(name)?;
        Some(if zone == ZoneName::Stack {
            self.stack_face(face)
        } else {
            self.whole_room(face)
        })
    }

    /// The face that shows the whole of the Room that `face` is a half of, and any other face
    /// itself.
    fn whole_room(&self, face: FaceId) -> FaceId {
        (self.wholes.iter())
            .find(|(half, _)| *half == face)
            .map_or(face, |(_, whole)| *whole)
    }
}
