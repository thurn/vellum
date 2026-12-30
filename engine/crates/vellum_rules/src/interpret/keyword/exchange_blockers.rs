//! Exchanging the creatures that block two attacking creatures
//! ([`vellum_card::KeywordEffect::ExchangeBlockers`]).
//!
//! Implements: none. Uses the combat module's rules of what may block (see CR 509.1b, CR 509.1h).

use vellum_card::Objects;

use crate::bitboard::Bitboard;
use crate::combat;
use crate::combat::requirements::could_be_blocked_by;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::State;

/// [`vellum_card::KeywordEffect::ExchangeBlockers`]: each creature that blocks exactly one of the
/// two `attackers` blocks the other instead, if every creature that blocks one of them could block
/// the other. Whether it could is asked as a declaration asks it, of the restrictions alone (see
/// [CR 509.1b]): "The defending player checks each creature they control to see whether it's
/// affected by any restrictions (effects that say a creature can't block, or that it can't block
/// unless some condition is met)." Blocking creatures that are tapped by now could block all the
/// same, since only choosing a blocker asks that.
///
/// Both attackers stay blocked, even one whose blockers have all left (see [CR 509.1h]): "A
/// creature remains blocked even if all the creatures blocking it are removed from combat." No
/// creature becomes a blocking creature and no attacker becomes blocked, so nothing triggers and
/// nothing remembers a new block (see CR 509.3a, see CR 509.3c). An attacker's band is blocked with
/// it (see CR 702.22h). The outcome is the blocking creatures that moved.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attackers: Objects,
) -> Result<Outcome<L>, Full> {
    let mut named = run.permanents(attackers);
    let s = run.state();
    let (Some(one), Some(other)) = (s.next_permanent(&mut named), s.next_permanent(&mut named))
    else {
        return Ok(Outcome::NOTHING);
    };
    let blocked = |slot| s.object(slot).is_attacking() && s.object(slot).is_blocked();
    if s.next_permanent(&mut named).is_some() || !blocked(one.slot()) || !blocked(other.slot()) {
        return Ok(Outcome::NOTHING);
    }
    let game = run.game();
    let (s, t) = (&mut *game.state, game.table);
    let (of_one, of_other) = (blockers(s, one.slot()), blockers(s, other.slot()));
    if !could_be_blocked_by(s, t, other.slot(), of_one)
        || !could_be_blocked_by(s, t, one.slot(), of_other)
    {
        return Ok(Outcome::NOTHING);
    }
    let mut moved = Bitboard::EMPTY;
    for (blockers, from, to) in [
        (of_one.filter(|slot| !of_other.contains(slot)), one, other),
        (of_other.filter(|slot| !of_one.contains(slot)), other, one),
    ] {
        let mut left = s.permanents_in(blockers);
        while let Some(blocker) = s.next_permanent(&mut left) {
            combat::undeclared::block_instead(s, t, blocker, from, to)?;
            moved.insert(blocker.slot());
        }
    }
    if game.sink.records() {
        game.sink.together();
        let mut left = s.permanents_in(moved);
        while let Some(blocker) = s.next_permanent(&mut left) {
            combat::undeclared::note_assignment(s, game.sink, blocker.slot());
        }
        game.sink.apart();
    }
    // A static ability may ask which creatures block which.
    layers::refresh(s, t, game.sink)?;
    Ok(Outcome::acted_on(run.state(), moved))
}

/// The creatures that block the attacking creature in `attacker`.
fn blockers<L: Layout>(s: &State<L>, attacker: L::Slot) -> Bitboard<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).blocks(attacker))
        .collect()
}
