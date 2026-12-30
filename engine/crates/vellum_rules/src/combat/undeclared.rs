//! A creature that comes to block an attacking creature without being declared as a blocker: one put
//! onto the battlefield blocking (see [CR 509.4]), or a blocking creature moved to another attacker.
//! An effect can also make an attacking creature blocked with no blocker at all.
//!
//! [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
//!
//! Implements: none. The callers and `combat::banding` declare the rules.

use vellum_card::Objects;
use vellum_kernel::reference::Permanent;

use super::banding;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{Event, EventKind, Sink};
use crate::stack::trigger;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Has `blocker` block `attacker`, and with it each other creature of its band (see
/// [CR 702.22h]). Only the abilities that trigger on an attacker becoming blocked see it (see
/// [CR 509.3c]).
///
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(crate) fn block_undeclared<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blocker: Permanent<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    let blocked_before: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_blocked())
        .collect();
    s.declare_blocker(blocker);
    s.block(blocker, attacker)?;
    if t.can(Capability::Banding) {
        banding::spread_block(s, blocker, attacker)?;
    }
    let attackers_of = |s: &State<L>| -> Bitboard<L::Slot> {
        s.object(blocker.slot())
            .blocked_attackers()
            .iter()
            .collect()
    };
    if t.can(Capability::ReadsEarlierBlocks) {
        let mut attackers = s.permanents_in(attackers_of(s));
        while let Some(attacker) = s.next_permanent(&mut attackers) {
            s.remember_block_pair(blocker, attacker)?;
        }
    }
    // A static ability may ask which creatures are blocking.
    layers::refresh(s, t, sink)?;
    if !t.listens_anywhere().hears(EventKind::Blocked) {
        return Ok(());
    }
    let mut attackers = s.permanents_in(attackers_of(s));
    while let Some(attacker) = s.next_permanent(&mut attackers) {
        let event = Event::Blocked {
            attacker: s.object_ref(attacker.slot()),
            blocker: s.object_ref(blocker.slot()),
            first_for_attacker: !blocked_before.contains(attacker.slot()),
            first_for_blocker: false,
            declared: false,
        };
        trigger::match_event(s, t, &event)?;
    }
    Ok(())
}

/// Has `blocker` stop blocking `from` and block `to` instead, which is blocked already, and with it
/// each other creature of its band (see [CR 702.22h]). It goes on blocking the rest of the band of
/// `from`, whose blocks nothing has ended (see [CR 702.22g]). The two creatures only changed places
/// with others, so no ability triggers.
///
/// [CR 702.22g]: https://yawgatog.com/resources/magic-rules/#R70222g
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(crate) fn block_instead<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    blocker: Permanent<L>,
    from: Permanent<L>,
    to: Permanent<L>,
) -> Result<(), Full> {
    s.block_instead(blocker, from, to)?;
    if t.can(Capability::Banding) {
        banding::spread_block(s, blocker, to)?;
    }
    Ok(())
}

/// [`vellum_card::Effect::BecomeBlocked`]: each unblocked attacking creature named becomes a
/// blocked creature with no creature blocking it (see [CR 509.1h]). Abilities that trigger as it
/// becomes blocked do, but not those of "becomes blocked by a creature" (see [CR 509.3c]). The
/// event names the attacker as its own blocker to say that none blocked it. The outcome is the
/// creatures that became blocked.
///
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
#[cold]
#[inline(never)]
pub(crate) fn become_blocked_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let mut objects = run.scene().objects(objects);
    if run.game().table.can(Capability::Banding) {
        objects = banding::with_band_members(run.state(), objects);
    }
    let mut affected = Bitboard::EMPTY;
    for &slot in run.in_game_order(objects)?.iter() {
        let game = run.game();
        let Some(attacker) = game.state.permanent_at(slot) else {
            continue;
        };
        let object = game.state.object(slot);
        if !object.is_attacking() || object.is_blocked() {
            continue;
        }
        game.state.become_blocked(attacker);
        affected.insert(slot);
        layers::refresh(game.state, game.table, game.sink)?;
        if game.table.listens_anywhere().hears(EventKind::Blocked) {
            let attacker = game.state.object_ref(slot);
            let event = Event::Blocked {
                attacker,
                blocker: attacker,
                first_for_attacker: true,
                first_for_blocker: false,
                declared: false,
            };
            trigger::match_event(game.state, game.table, &event)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), affected))
}
