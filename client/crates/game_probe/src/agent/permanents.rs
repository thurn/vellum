//! Checks that the table draws every permanent on the battlefield, as a card of its own, a card
//! tucked under its host or one of the cards a pile's count says it holds.

use game_play::play::record::ScriptRecord;
use kit_frame::frame::{Frame, Place, StateBits};
use kit_probe::agent::tree::locator_of;
use kit_probe::agent::{Fault, Rule, Subject};
use kit_scene::hit::bounds;
use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::ZoneName;

use super::face_check::battlefield_place;
use super::steps::card_of;

/// The permanents one recorded view shows, while the table stands as that view left it.
struct Shown {
    from: u64,
    /// Exclusive: when the next view arrives.
    until: u64,
    permanents: Vec<Permanent>,
}

struct Permanent {
    slot: usize,
    /// How many permanents it stands for.
    count: u64,
    /// Its row, or `None` for one attached to another.
    place: Option<Place>,
}

/// What every settled frame of a recording must draw.
#[derive(Default)]
pub struct Permanents(Vec<Shown>);

impl Permanents {
    /// Reads `views`, given to the client at the times `given_at`, and the scripts `history`
    /// that played them.
    #[must_use]
    pub fn collect(views: &[GameUpdate], given_at: &[u64], history: &[ScriptRecord]) -> Self {
        let mut settled = 0;
        let shown = views.iter().zip(given_at).enumerate();
        let shown = shown.map(|(index, (update, &given))| {
            let ends = (history.iter())
                .filter(|script| script.steps.first().is_some_and(|s| s.view == index + 1))
                .filter_map(|script| script.real(script.end));
            settled = ends.fold(settled.max(given), u64::max);
            let permanents = (update.view.objects.iter())
                .filter(|object| object.zone == ZoneName::Battlefield)
                .map(|object| Permanent {
                    slot: object.slot.0.into(),
                    count: object.count,
                    place: battlefield_place(object),
                })
                .collect();
            Shown {
                from: settled,
                until: given_at.get(index + 1).copied().unwrap_or(u64::MAX),
                permanents,
            }
        });
        Self(shown.collect())
    }

    /// Reports each permanent of the view standing at `at` that `frame` does not draw. A frame
    /// in which a card moves is not judged.
    pub fn check(&self, frame: &Frame, at: u64, faults: &mut Vec<Fault>) {
        let standing = self.0.iter().find(|v| v.from <= at && at < v.until);
        let moving = (frame.resolved.iter()).any(|element| element.state.has(StateBits::MOVING));
        let Some(standing) = standing.filter(|_| !moving) else {
            return;
        };
        // In each row: the permanents it holds, and those its cards and pile counts show.
        let mut rows: Vec<(Place, u64, u64, Option<u32>)> = Vec::new();
        let mut attached = Vec::new();
        for permanent in &standing.permanents {
            let index = card_of(frame, permanent.slot);
            // What is attached lies under its host, which may be in another side's row.
            let Some(place) = permanent.place else {
                if index.is_none() {
                    attached.push(permanent.slot);
                }
                continue;
            };
            let counted = index.map_or(0, |index| frame.resolved[index as usize].count);
            match rows.iter_mut().find(|row| row.0 == place) {
                Some(row) => {
                    row.1 += permanent.count;
                    row.2 += counted;
                    row.3 = row.3.or(index);
                }
                None => rows.push((place, permanent.count, counted, index)),
            }
        }
        // A pile that counts its row hides what is tucked under its cards too.
        let piled = (frame.resolved.iter()).any(|element| element.count > 1);
        for slot in attached.into_iter().filter(|_| !piled) {
            faults.push(Fault {
                rule: Rule::Drawn,
                elements: Vec::new(),
                at,
                message: format!("the attached permanent in slot {slot} is not on the table"),
            });
        }
        for (place, held, counted, index) in rows {
            if counted >= held {
                continue;
            }
            let subject = index.map(|index| Subject {
                locator: locator_of(frame, index),
                rect: bounds(&frame.resolved[index as usize]),
            });
            faults.push(Fault {
                rule: Rule::Drawn,
                elements: subject.into_iter().collect(),
                at,
                message: format!(
                    "{place:?} holds {held} permanents, but its cards and pile counts show {counted}"
                ),
            });
        }
    }
}
