//! Who put each permanent of a batch onto the battlefield, for "whenever a player puts [a
//! permanent] onto the battlefield" ([`TriggerEvent::PutOntoBattlefieldBy`]).
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).
//!
//! [`TriggerEvent::PutOntoBattlefieldBy`]: vellum_card::TriggerEvent::PutOntoBattlefieldBy

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::{State, Zone};

/// Notes who put each permanent of `moved`, a batch that has just entered for `reason`: each
/// move's slot, the zones it left and reached, and whose control the instruction put it under, if
/// it said. `taker` is the player the batch names as doing it.
///
/// A player who casts or plays a card puts it there. An effect's permanent is put there by the
/// player told to, or else by the effect's controller, under whoever's control it enters (see CR
/// 110.2a). A token is put there by its creator, who is its owner (see CR 111.2).
#[cold]
#[inline(never)]
pub(crate) fn note<L: Layout>(
    s: &mut State<L>,
    taker: Option<Seat>,
    moved: impl Iterator<Item = (L::Slot, Zone, Zone, Option<Seat>)>,
    reason: Reason,
) -> Result<(), Full> {
    for (slot, from, dest, under) in moved {
        if dest != Zone::Battlefield {
            continue;
        }
        let object = s.object(slot);
        let owner = object.owner();
        let putter = if object.is_token() {
            owner
        } else {
            #[allow(
                clippy::wildcard_enum_match_arm,
                reason = "any other instruction has a player who carries it out"
            )]
            match reason {
                // Its caster, also where another player took the spell (see CR 601.2a).
                Reason::Resolve => s.spell_taken_from(slot),
                // What returns as the exiling permanent leaves is put there by no
                // instruction to a player (see CR 610.3): the permanent's controller.
                Reason::Return => None,
                // A card from a hand or library under its owner's control was put there by
                // its owner, though another player's instruction may have told them to.
                _ if matches!(from, Zone::Hand | Zone::Library)
                    && under.is_none_or(|player| Some(player) == owner) =>
                {
                    owner
                }
                // None where each owner puts their own cards.
                _ => taker,
            }
        };
        if let Some(player) = putter {
            s.note_put_onto_battlefield_by(slot, player)?;
        }
    }
    Ok(())
}
