//! Reselecting which player or permanent an attacking creature is attacking
//! ([`vellum_card::KeywordEffect::ReselectAttackTarget`]).
//!
//! Implements: CR 508.7

use vellum_card::{Objects, Part, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::combat;
use crate::continuous::layers;
use crate::decision::Opt;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, State};

/// [`vellum_card::KeywordEffect::ReselectAttackTarget`]: for each of `attackers` that is
/// attacking, in game order, the controller of the spell or ability reselects what it attacks.
/// The creature stays the attacker it was ([CR 508.7a]): "The attacking creature isn’t removed
/// from combat and it isn’t considered to have attacked a second time." So nothing triggers on
/// it, and what it attacked as it was declared is still what it attacked this turn.
///
/// Each choice is among everything it could attack, whatever the rules about declaring it say
/// ([CR 508.7b]): "that creature isn’t affected by requirements or restrictions that apply to
/// the declaration of attackers." Those are its controller's opponents, their planeswalkers and
/// the battles they protect ([CR 508.7c]). Only the active player's creatures attack, so they are
/// the defending players' ([`combat::attack_targets`]).
///
/// What it attacks now is one of the choices, and keeping it is how a player declines when
/// `optional`. A creature that attacks nothing, because the planeswalker it attacked has left,
/// has no such choice, so its chooser is asked first whether to reselect. A creature that could
/// attack nothing else is not asked about. The outcome is the creatures that attack something
/// else now.
///
/// [CR 508.7a]: https://yawgatog.com/resources/magic-rules/#R5087a
/// [CR 508.7b]: https://yawgatog.com/resources/magic-rules/#R5087b
/// [CR 508.7c]: https://yawgatog.com/resources/magic-rules/#R5087c
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attackers: Objects,
    optional: bool,
    players_only: bool,
) -> Result<Outcome<L>, Stop> {
    let mut named = run.permanents(attackers);
    let mut attacking = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut named) {
        if run.state().object(permanent.slot()).is_attacking() {
            attacking.insert(permanent.slot());
        }
    }
    let mut changed = Bitboard::EMPTY;
    let (game, resolution) = run.resolving();
    let chooser = resolution.controller();
    for &slot in game.state.in_game_order(game.table, attacking)?.iter() {
        let all = combat::attack_targets(game.state)?;
        let now = attacked_now(game.state, slot);
        // Keeping what it attacks now stays a choice, even a planeswalker.
        let players: Vec<Opt<L>>;
        let targets = if players_only {
            players = (all.as_slice().iter().copied())
                .filter(|&at| !matches!(at, Opt::Defender(Some(_))) || Some(at) == now)
                .collect();
            players.as_slice()
        } else {
            all.as_slice()
        };
        if now.is_some_and(|now| targets == [now]) {
            continue;
        }
        let aimed = Bitboard::single(slot);
        if optional
            && now.is_none()
            && !choices::yes_no(game, resolution, chooser, Prompt::new(Purpose::May), aimed)?
        {
            continue;
        }
        let prompt = Prompt::new(Purpose::Attack).part(Part::Aim);
        let chosen = choices::aim(game, resolution, chooser, aimed, targets, prompt)?;
        if Some(chosen) == now {
            continue;
        }
        let target = if let Opt::AttackPlayer(player) = chosen {
            AttackTarget::Player(player)
        } else if let Opt::Defender(Some(permanent)) = chosen {
            combat::battles::attacked(game.state, permanent)
        } else {
            AttackTarget::Player(
                (game.state.defending_players().sole()).expect("the one defending player"),
            )
        };
        if let Some(permanent) = game.state.permanent_at(slot) {
            game.state.choose_attacked(permanent, target);
            // What it attacks can be read by a static ability.
            layers::refresh(game.state, game.table, game.sink)?;
            changed.insert(slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), changed))
}

/// [`vellum_card::KeywordEffect::MoveAttackers`]: each of `attackers` that is attacking now
/// attacks `player`, and nobody chooses anything. As with a reselection, it is not attacking
/// anew ([CR 508.7a]) and restrictions on declaring attackers don't apply ([CR 508.7b]). The
/// new player must be an opponent of its controller ([CR 508.7c]): "The reselected player,
/// planeswalker, or battle must be an opponent of the attacking creature’s controller".
/// Otherwise it keeps what it attacks. The outcome is the creatures that attack something else now.
///
/// [CR 508.7a]: https://yawgatog.com/resources/magic-rules/#R5087a
/// [CR 508.7b]: https://yawgatog.com/resources/magic-rules/#R5087b
/// [CR 508.7c]: https://yawgatog.com/resources/magic-rules/#R5087c
#[cold]
#[inline(never)]
pub(super) fn move_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    attackers: Objects,
    player: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let mut named = run.permanents(attackers);
    let mut changed = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut named) {
        let slot = permanent.slot();
        let state = run.state();
        if !state.object(slot).is_attacking()
            || !state.defending_players().contains(player)
            || state.object(slot).attack_target() == Some(AttackTarget::Player(player))
        {
            continue;
        }
        let (game, _) = run.resolving();
        game.state
            .choose_attacked(permanent, AttackTarget::Player(player));
        // What it attacks can be read by a static ability.
        layers::refresh(game.state, game.table, game.sink)?;
        changed.insert(slot);
    }
    Ok(Outcome::acted_on(run.state(), changed))
}

/// The choice that keeps the attacking creature in `slot` attacking what it attacks, or `None`
/// when it attacks nothing.
fn attacked_now<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Opt<L>> {
    match s.object(slot).attack_target()? {
        AttackTarget::Player(_) if s.defending_players().count() == 1 => Some(Opt::Defender(None)),
        AttackTarget::Player(player) => Some(Opt::AttackPlayer(player)),
        AttackTarget::Planeswalker(at) | AttackTarget::Battle(at) => Some(Opt::Defender(Some(at))),
        AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => None,
    }
}
