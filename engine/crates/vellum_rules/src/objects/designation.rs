//! Class levels, solved Cases, the ∞ abilities of harnessed permanents, and the abilities after
//! an anchor word.
//!
//! Implements: CR 717.2a, CR 720.3a, CR 720.3c

use vellum_card::Designation;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::derive::Rederive;
use vellum_kernel::memos::ObjectMarks;

use crate::card::{Ability, AbilityKind, Act};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind, Sink};
use crate::stack::trigger;
use crate::state::{AbilityMask, Memo, ObjectRef, State};
use crate::table::GameTable;

/// The Class abilities below a level bar are present from that level onward ([CR 717.2a]):
/// "As long as this Class is level N or greater, it has [abilities]." A Solved ability can
/// affect the game, trigger or be activated only if the Case "has the solved designation"
/// ([CR 720.3c]).
///
/// [CR 717.2a]: https://yawgatog.com/resources/magic-rules/#R7172a
/// [CR 720.3c]: https://yawgatog.com/resources/magic-rules/#R7203c
#[inline]
pub(crate) fn available<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: &Ability,
) -> bool {
    match ability.designation() {
        Designation::AtLevel(level) => s.class_level(slot) >= level,
        Designation::Solved => s.is_solved(slot),
        // See CR 702.186b: "As long as this permanent is harnessed, it has [ability]."
        Designation::Infinity => s.marks(slot).contains(ObjectMarks::HARNESSED),
        Designation::MaxSpeed => crate::game::speed::at_max(s, slot),
        // See CR 614.12c: "As long as [anchor word] was chosen as this permanent entered the
        // battlefield, this permanent has [ability]." A permanent that became a copy since was
        // never asked, or chose for the card it was.
        Designation::Anchor(_) => {
            if let Some(ChosenValue::Anchor(n)) = s.chosen_of(slot, vellum_card::ChosenKind::Anchor)
            {
                t.anchor(n).is_some_and(|word| word.marks(ability))
            } else {
                false
            }
        }
        Designation::None
        | Designation::Landfall
        | Designation::Enrage
        | Designation::Inspired
        | Designation::Coven
        | Designation::Corrupted
        | Designation::Undergrowth
        | Designation::Magecraft
        | Designation::Valiant
        | Designation::Battalion
        | Designation::Heroic
        | Designation::Lieutenant
        | Designation::Eminence
        | Designation::Domain
        | Designation::Strive
        | Designation::Imprint
        | Designation::Revolt
        | Designation::LevelUp(_)
        | Designation::ToSolve
        | Designation::Siege => true,
    }
}

/// Records unavailable abilities alongside those the face lost in layer 1. Continuous
/// effects still remove the remaining abilities in layer 6 (see [CR 613.1f]).
///
/// Reports whether any ability is unavailable and whether one is a mana ability.
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
#[cold]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
pub(crate) fn withhold<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
) -> Result<(bool, bool), Full> {
    let mut missing = false;
    let mut missing_mana = false;
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        let definition = s.definition(slot);
        let (card, face) = definition.record(t);
        let Some(designated) = t.designated_abilities(card, face) else {
            continue;
        };
        let abilities = definition.face(t).abilities;
        let mut lost = s.rows()[i].lost;
        for index in designated {
            let ability = &abilities[index.index()];
            if !available(s, t, slot, ability) {
                lost = lost.with(index).ok_or(Full::here())?;
                missing = true;
                missing_mana |= ability.kind() == AbilityKind::Mana;
            }
        }
        s.results()[i].lost = lost;
    }
    Ok((missing, missing_mana))
}

/// "[Cost]: This Class’s level becomes N. Activate only if this Class is level N-1 and
/// only as a sorcery" ([CR 717.2a]). An ability that triggers at the new level sees the
/// permanent's newly available abilities (see [CR 603.10]): "objects that exist immediately
/// after an event are checked to see if the event matched any trigger conditions".
/// The Case's effect makes the designation after its intervening condition was checked
/// ([CR 720.3a]): "if [condition] and this Case is not solved, this Case becomes solved."
/// `controller`, who controls the resolving ability, is the player who solves the Case, which
/// abilities may trigger on ([`Act::SolvesCase`]).
///
/// [CR 717.2a]: https://yawgatog.com/resources/magic-rules/#R7172a
/// [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
/// [CR 720.3a]: https://yawgatog.com/resources/magic-rules/#R7203a
#[cold]
pub fn resolve<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    source: Option<ObjectRef<L>>,
    controller: Seat,
    designation: Designation,
) -> Result<(), Full> {
    let Some(source) = source.filter(|&r| s.permanent(r).is_some()) else {
        return Ok(());
    };
    match designation {
        Designation::LevelUp(level) if s.class_level(source.slot) != level => {
            s.set_class_level(source.slot, level)?;
            layers::refresh(s, t, sink)?;
            let changed = Event::ClassLevel {
                object: source,
                level,
            };
            trigger::match_event(s, t, &changed)?;
            sink.note(changed);
            Ok(())
        }
        // A Case that another copy of the ability solved in the meantime is solved already, and
        // nobody solves it again.
        Designation::ToSolve if !s.is_solved(source.slot) => {
            s.remember(source.slot, Memo::Solved)?;
            layers::refresh(s, t, sink)?;
            // For the cue on the Case, which nothing in the rules reads.
            if sink.records_resolution() {
                sink.note(Event::PermanentAffected {
                    object: source,
                    controller: s.controller(source.slot),
                    source_controller: controller,
                    impact: None,
                });
            }
            if t.listens_anywhere().hears(EventKind::Acted) {
                trigger::player_acted(s, t, controller, Act::SolvesCase)?;
            }
            Ok(())
        }
        Designation::None
        | Designation::ToSolve
        | Designation::LevelUp(_)
        | Designation::AtLevel(_)
        | Designation::Solved
        | Designation::Infinity
        | Designation::Anchor(_)
        | Designation::Landfall
        | Designation::Enrage
        | Designation::Inspired
        | Designation::Coven
        | Designation::Corrupted
        | Designation::Undergrowth
        | Designation::Magecraft
        | Designation::Valiant
        | Designation::Battalion
        | Designation::Heroic
        | Designation::Lieutenant
        | Designation::Eminence
        | Designation::Domain
        | Designation::Strive
        | Designation::Imprint
        | Designation::Revolt
        | Designation::MaxSpeed
        | Designation::Siege => Ok(()),
    }
}
