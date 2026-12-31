//! Creating tokens that block an attacking creature
//! ([`Effect::CreateTokensBlocking`](vellum_card::Effect::CreateTokensBlocking)), and putting cards
//! onto the battlefield blocking one ([`vellum_card::Bring::PutBlocking`]).
//!
//! Implements: CR 509.4

use vellum_card::{Arrival, BlockingTokens, Objects, Players, PutOnto};
use vellum_kernel::reference::Permanent;

use super::tokens;
use crate::bitboard::Bitboard;
use crate::card::{Stop, Types};
use crate::combat;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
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
    block_with(run, created.objects, attacker)?;
    Ok(created)
}

/// [`Bring::CopiesBlocking`](vellum_card::Bring::CopiesBlocking): creates for each
/// creature `attackers` names a token that's a copy of it and that's blocking it, under the rules
/// of [`create`]. The tokens enter together (see [CR 608.2f]), and each blocks only the creature
/// it copies, whether or not that creature has an evasion ability (see [CR 509.4b]). The outcome
/// is the tokens.
///
/// [CR 509.4b]: https://yawgatog.com/resources/magic-rules/#R5094b
/// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
#[cold]
#[inline(never)]
pub(crate) fn create_copies<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    attackers: Objects,
) -> Result<Outcome<L>, Stop> {
    let (created, copies) = tokens::create_copy_of_each(run, player, attackers)?;
    for (attacker, tokens) in copies {
        block_with(run, tokens, Some(attacker))?;
    }
    Ok(created)
}

/// Puts onto the battlefield what `put` says, blocking the creature `blocked` names
/// ([`vellum_card::Bring::PutBlocking`]), under the same rules as the tokens of [`create`]. The
/// outcome is the permanents that entered.
#[cold]
#[inline(never)]
pub(crate) fn put<L: Layout>(
    run: &mut Run<'_, '_, L>,
    put: &PutOnto,
    blocked: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut named = run.permanents(blocked);
    let attacker = run.state().next_permanent(&mut named);
    let entered = super::put_onto(run, put, None, None)?;
    block_with(run, entered.objects, attacker)?;
    Ok(entered)
}

/// Has each creature of `entered`, which just entered the battlefield, block `attacker` if it can be
/// blocking it there (see CR 509.4a). An effect that asks later which creatures blocked this turn finds
/// none of them, which is why no block of theirs is kept for the turn (see CR 509.4).
fn block_with<L: Layout>(
    run: &mut Run<'_, '_, L>,
    entered: Bitboard<L::Slot>,
    attacker: Option<Permanent<L>>,
) -> Result<(), Stop> {
    let Some(attacker) = attacker else {
        return Ok(());
    };
    let (game, _) = run.resolving();
    let s = &mut *game.state;
    if !combat::in_combat(s.turn().step()) || !s.object(attacker.slot()).is_attacking() {
        return Ok(());
    }
    let Some(defender) = defending(s, attacker.slot()) else {
        return Ok(());
    };
    let mut blockers = s.permanents_in(entered.filter(|slot| {
        s.controller(slot) == defender && s.derived(slot).types.contains(Types::CREATURE)
    }));
    // A stack of identical attacking tokens is that many creatures, and each blocker blocks one
    // of them, sharing them out if there are more blockers than creatures.
    let mut blocked = Vec::new();
    let mut next = 0;
    while let Some(blocker) = s.next_permanent(&mut blockers) {
        let one = tokens::stack::split_one(s, game.sink, attacker.slot())?;
        // Once the stack is down to one creature, it can't be split: go round them again.
        let slot = if blocked.contains(&one) {
            blocked[next % blocked.len()]
        } else {
            blocked.push(one);
            one
        };
        next += 1;
        let attacker = s
            .permanent_at(slot)
            .expect("an attacker split from its stack");
        combat::block_undeclared(s, game.table, game.sink, blocker, attacker)?;
    }
    Ok(())
}

/// The defending player for the creature in `slot`, one still attacking though the planeswalker or
/// battle it attacked has left (see CR 506.4c): the player who controlled the planeswalker, or the
/// one defending player.
pub(crate) fn defending<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Seat> {
    if let Some(AttackTarget::RemovedPlaneswalker(player)) = s.object(slot).attack_target() {
        return Some(player);
    }
    s.defending_player(slot).or_else(|| {
        let all = s.defending_players();
        (all.count() == 1).then(|| all.in_seat_order().next())?
    })
}
