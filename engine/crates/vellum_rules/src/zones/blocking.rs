//! Creating tokens that block an attacking creature
//! ([`Effect::CreateTokensBlocking`](vellum_card::Effect::CreateTokensBlocking)).
//!
//! Implements: CR 509.4

use vellum_card::{Arrival, BlockingTokens};

use super::tokens;
use crate::card::{Stop, Types};
use crate::combat;
use crate::continuous::layers;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind};
use crate::stack::trigger;
use crate::state::{AttackTarget, State};

/// Creates the tokens `made` says, blocking the creature it names ([CR 509.4]): "If a creature is
/// put onto the battlefield blocking, its controller chooses which attacking creature it's
/// blocking as it enters the battlefield (unless the effect that put it onto the battlefield
/// specifies what it's blocking). A creature put onto the battlefield this way is “blocking” but,
/// for the purposes of trigger events and effects, it never “blocked.”" So no
/// "blocks" ability triggers. A "becomes blocked by a creature" ability of the attacker does
/// (see [CR 509.3d]): "In addition, it will trigger if a creature is put onto the battlefield blocking
/// that creature." Nothing asks whether the block could have been declared ([CR 509.4b]): "A
/// creature that's put onto the battlefield blocking isn't affected by requirements or
/// restrictions that apply to the declaration of blockers."
///
/// The tokens are created all the same when they can't block it ([CR 509.4a]): "If the effect
/// that puts a creature onto the battlefield blocking specifies it's blocking a certain creature
/// and that creature is no longer attacking, the creature is put onto the battlefield but is
/// never considered a blocking creature. The same is true if the controller of the creature
/// that's put onto the battlefield blocking isn't a defending player for the specified attacking
/// creature." A token that is not a creature blocks nothing (see CR 506.3a). The outcome is the
/// tokens.
///
/// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
/// [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
/// [CR 509.4a]: https://yawgatog.com/resources/magic-rules/#R5094a
/// [CR 509.4b]: https://yawgatog.com/resources/magic-rules/#R5094b
#[cold]
#[inline(never)]
pub(crate) fn create<L: Layout>(
    run: &mut Run<'_, '_, L>,
    made: &BlockingTokens,
) -> Result<Outcome<L>, Stop> {
    let mut named = run.permanents(made.blocking);
    let attacker = run.state().next_permanent(&mut named);
    let created =
        tokens::create_instruction(run, made.player, made.token, made.count, Arrival::NONE)?;
    let Some(attacker) = attacker else {
        return Ok(created);
    };
    let (game, _) = run.resolving();
    let s = &mut *game.state;
    if !combat::in_combat(s.turn().step()) || !s.object(attacker.slot()).is_attacking() {
        return Ok(created);
    }
    let Some(defender) = defending(s, attacker.slot()) else {
        return Ok(created);
    };
    let mut blockers = s.permanents_in(created.objects.filter(|slot| {
        s.controller(slot) == defender && s.derived(slot).types.contains(Types::CREATURE)
    }));
    while let Some(blocker) = s.next_permanent(&mut blockers) {
        let first_for_attacker = !s.object(attacker.slot()).is_blocked();
        s.declare_blocker(blocker);
        s.block(blocker, attacker)?;
        if game.table.can(crate::table::Capability::ReadsEarlierBlocks) {
            s.remember_block_pair(blocker, attacker)?;
        }
        // A static ability may ask which creatures are blocking.
        layers::refresh(s, game.table, game.sink)?;
        if game.table.listens_anywhere().hears(EventKind::Blocked) {
            let event = Event::Blocked {
                attacker: s.object_ref(attacker.slot()),
                blocker: s.object_ref(blocker.slot()),
                first_for_attacker,
                first_for_blocker: false,
                declared: false,
            };
            trigger::match_event(s, game.table, &event)?;
        }
    }
    Ok(created)
}

/// The defending player for the creature in `slot`, one still attacking though the planeswalker or
/// battle it attacked has left (see CR 506.4c): the player who controlled the planeswalker, or the
/// one defending player.
fn defending<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Seat> {
    if let Some(AttackTarget::RemovedPlaneswalker(player)) = s.object(slot).attack_target() {
        return Some(player);
    }
    s.defending_player(slot).or_else(|| {
        let all = s.defending_players();
        (all.count() == 1).then(|| all.in_seat_order().next())?
    })
}
