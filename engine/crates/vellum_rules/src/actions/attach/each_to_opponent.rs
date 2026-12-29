//! "For each Aura attached to you, attach it to an opponent of your choice."
//!
//! Implements: none. The parent module attaches each Aura.

use vellum_card::{Objects, Players, Prompt, Purpose};

use super::{end_while_attached, is_aura, may_enchant_player};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};

/// [`Effect::ReattachEachToChosenOpponent`](vellum_card::Effect::ReattachEachToChosenOpponent):
/// the controller of what is resolving chooses an opponent for each of the Auras in game order,
/// each token of a stack apart, among those it could enchant and is not on already, since no illegal
/// option can be chosen (see CR 608.2d). With one such opponent nothing is asked, and with none
/// the Aura stays (see CR 701.3b). Then all of them move. The outcome is the Auras that moved.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    auras: Objects,
) -> Result<Outcome<L>, Stop> {
    let slots = run.permanents(auras).slots();
    let you = run.you();
    let opponents: Vec<Seat> = run.in_turn_order(Players::EachOpponent).collect();
    let mut chosen: Vec<(L::Slot, Seat)> = Vec::new();
    let game = run.game();
    let order = game.state.in_game_order(game.table, slots)?;
    for &aura in order.iter() {
        let game = run.game();
        let (s, t) = (&*game.state, game.table);
        if !is_aura(s, t, aura) {
            continue;
        }
        let legal: Vec<Seat> = (opponents.iter().copied())
            .filter(|&opponent| {
                s.object(aura).enchanted_player() != Some(opponent)
                    && may_enchant_player(s, t, aura, opponent)
            })
            .collect();
        if legal.is_empty() {
            continue;
        }
        for _ in 0..run.state().multiplicity(aura) {
            let (game, resolution) = run.resolving();
            let answer = choices::option(
                game,
                resolution,
                you,
                DecisionKind::ChooseObject,
                legal.iter().map(|&opponent| Opt::Player(opponent)),
                Prompt::new(Purpose::ChoosePlayer),
                Bitboard::single(aura),
            )?;
            let Opt::Player(opponent) = answer else {
                unreachable!("an answer among the players offered")
            };
            chosen.push((aura, opponent));
        }
    }
    let game = run.game();
    let mut moved = Bitboard::EMPTY;
    for (aura, opponent) in chosen {
        moved.insert(put_on_player(game, aura, opponent)?);
    }
    // An instruction after this one may read the layer results of the Auras.
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    crate::continuous::bound::settle_unmatched(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(game.state, moved))
}

/// Takes the Aura in `aura`, or one token of a stack of them, from where it is and puts it onto
/// `player`, whom it can enchant. Returns the slot of the Aura that moved. The caller brings the
/// layer results up to date.
pub(super) fn put_on_player<L: Layout>(
    game: &mut Game<'_, L>,
    aura: L::Slot,
    player: Seat,
) -> Result<L::Slot, Full> {
    let aura = crate::zones::tokens::stack::split_one(game.state, game.sink, aura)?;
    let attachment = game
        .state
        .permanent_at(aura)
        .expect("a selected attachment");
    // Moving from another host is becoming unattached from it (see CR 701.3d).
    if game.state.object(aura).attachment().is_some() {
        crate::stack::trigger::unattaching(game.state, game.table, aura)?;
        end_while_attached(game.state, attachment);
    }
    game.state.attach_to_player(attachment, player);
    Ok(aura)
}
