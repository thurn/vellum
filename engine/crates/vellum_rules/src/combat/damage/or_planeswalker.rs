//! "Deals N damage to that player or a planeswalker that player controls", with no target: the
//! ability's controller says which as the instruction resolves.
//!
//! Implements: none. The combat damage module declares the rules of dealing damage.

use vellum_card::{Amount, Players, Purpose, Types};

use super::deal_to;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::Zone;
use crate::zones::tokens::stack::split_one;

/// [`Effect::DealDamageToPlayerOrPlaneswalker`](vellum_card::Effect::DealDamageToPlayerOrPlaneswalker):
/// for each of `players` in turn order, the controller chooses that player or one of the
/// planeswalkers they control (see CR 608.2d), and that one is dealt the damage
/// (see CR 120.3). A player with no planeswalker is dealt it with no question.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    amount: Amount,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let amount = run.scene().amount(amount)?;
    let you = run.you();
    // Every choice is made before any damage, which is all dealt at once.
    let mut to_players = PlayerSet::NOBODY;
    let mut among = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let s = run.state();
        let table = run.scene().t;
        let walkers = s.in_zone(Zone::Battlefield).filter(|slot| {
            s.controller(slot) == player && s.types(table, slot).intersects(Types::PLANESWALKER)
        });
        let chosen = if walkers.is_empty() {
            Opt::Player(player)
        } else {
            let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
            list.push(Opt::Player(player))?;
            let walkers = crate::engine::collapse(s, walkers);
            crate::decision::Candidates::<L>::extend_options(&mut list, walkers, |out, slot| {
                out.push(Opt::Object(slot))
            })?;
            let prompt = vellum_card::Prompt::new(Purpose::Choose).most(1);
            let d = Decision::options(you, DecisionKind::ChooseObject, list, prompt);
            let (game, resolution) = run.resolving();
            let answer = resolution.answer(game, &d)?;
            d.candidates
                .option(answer)
                .expect("an answer among the options")
        };
        if let Opt::Object(slot) = chosen {
            // One token of a stack is chosen, and only it is dealt the damage.
            let game = run.game();
            among.insert(split_one(game.state, game.sink, slot)?);
        } else {
            to_players.insert(player);
        }
    }
    let among = (!among.is_empty()).then_some(among);
    Ok(deal_to(run, Some(to_players), among, None, amount)?)
}

/// [`ChoiceEffect::DealDamageToCreatureOrPlayer`](vellum_card::ChoiceEffect::DealDamageToCreatureOrPlayer):
/// the ability's controller chooses a creature on the battlefield or a player as the instruction
/// resolves (see CR 608.2d), without targeting, and the resolving source deals `amount` damage
/// to that creature or player (see CR 120.3).
#[cold]
#[inline(never)]
pub(crate) fn to_creature_or_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    amount: Amount,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let amount = run.scene().amount(amount)?;
    let you = run.you();
    let s = run.state();
    let table = run.scene().t;
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for player in s.players_in_turn_order(s.players()) {
        list.push(Opt::Player(player))?;
    }
    let creatures = s
        .in_zone(Zone::Battlefield)
        .filter(|slot| s.types(table, slot).intersects(Types::CREATURE));
    let creatures = crate::engine::collapse(s, creatures);
    crate::decision::Candidates::<L>::extend_options(&mut list, creatures, |out, slot| {
        out.push(Opt::Object(slot))
    })?;
    let chosen = match list.len() {
        0 => return Ok(Outcome::NOTHING),
        1 => list.as_slice()[0],
        _ => {
            let prompt = vellum_card::Prompt::new(Purpose::Choose).most(1);
            let d = Decision::options(you, DecisionKind::ChooseObject, list, prompt);
            let (game, resolution) = run.resolving();
            let answer = resolution.answer(game, &d)?;
            d.candidates
                .option(answer)
                .expect("an answer among the options")
        }
    };
    if let Opt::Object(slot) = chosen {
        let game = run.game();
        let slot = split_one(game.state, game.sink, slot)?;
        Ok(deal_to(
            run,
            None,
            Some(Bitboard::single(slot)),
            None,
            amount,
        )?)
    } else if let Opt::Player(player) = chosen {
        Ok(deal_to(
            run,
            Some(PlayerSet::only(player)),
            None,
            None,
            amount,
        )?)
    } else {
        unreachable!("only players and creatures were offered")
    }
}
