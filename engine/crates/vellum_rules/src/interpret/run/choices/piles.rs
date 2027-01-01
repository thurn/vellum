//! Cards every player sees, separated into two piles, one of which another player chooses
//! ([`vellum_card::ChoiceEffect::SeparateObjects`]), and each player's permanents separated into
//! piles, one of which is chosen at random
//! ([`vellum_card::ChoiceEffect::SeparatePermanentsRandom`]).
//!
//! Implements: none. The rules on piles belong to the module that separates a library's cards.

use vellum_card::prompt::Place;
use vellum_card::{ChoiceEffect, Filter, Objects, Part, Players, Prompt, Purpose};

use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, PerPlayer, Table};
use crate::replacement::event::Reason;
use crate::state::State;
use crate::state::Zone;
use crate::zones;

/// The places of a separation into piles with no labels ([`next_pile`]).
pub(super) const UNLABELLED: [Place; 2] = [Place::None; 2];

/// "Exile up to five target creature cards from graveyards. An opponent separates those cards
/// into two piles. Put all cards from the pile of your choice onto the battlefield under your
/// control and the rest into their owners' graveyards."
///
/// The separator picks the cards of the first pile, and the rest are the second (see CR 700.3a).
/// Either pile may be empty (see CR 700.3d), and the pile is asked for even then. With no card
/// nothing is asked. Which opponent separates is chosen as the instruction is reached (see CR
/// 608.2d). The outcome is the cards of the pile chosen.
#[cold]
#[inline(never)]
pub(super) fn separate_objects<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    (separator, chooser): (Players, Players),
    (chosen_zone, under_chooser, other_zone): (Zone, bool, Zone),
) -> Result<Outcome<L>, Stop> {
    let cards = run.scene().objects(objects);
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.you();
    let Some(separator) = choices::choose_a_player(run, you, separator)? else {
        return Ok(Outcome::NOTHING);
    };
    crate::interpret::note_guess_or_pile(run)?;
    let count = |state: &State<L>, cards| {
        u16::try_from(state.each_token(cards).count()).unwrap_or(u16::MAX)
    };
    let prompt = Prompt::new(Purpose::SeparateRevealed)
        .part(Part::First)
        .count(count(run.state(), cards));
    let mut first = Bitboard::EMPTY;
    while !(cards & !first).is_empty() {
        let left = cards & !first;
        let (game, resolution) = run.resolving();
        let prompt = prompt.most(count(game.state, left));
        let Some(slot) = choices::pick_or_end(game, resolution, separator, left, prompt)? else {
            break;
        };
        first.insert(slot);
    }
    let second = cards & !first;
    let Some(chooser) = choices::choose_a_player(run, you, chooser)? else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChooseRevealedPile).count(count(game.state, cards));
    let (chosen, other) = if choices::choose_pile(game, resolution, chooser, first, prompt)? {
        (first, second)
    } else {
        (second, first)
    };
    if under_chooser && chosen_zone == Zone::Battlefield {
        zones::put_onto_battlefield_under(game, chooser, chosen, false)?;
    } else {
        zones::move_all_by(game, you, chosen, chosen_zone, Reason::Effect)?;
    }
    // The chosen pile moves first, so that nothing entering finds the other pile there already:
    // the two move at one time.
    zones::move_all_by(game, you, other, other_zone, Reason::Effect)?;
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// The permanents `player` controls that `among` accepts and that are in none of the piles made
/// so far, whose permanents are `taken`.
pub(super) fn left<L: Layout>(
    run: &Run<'_, '_, L>,
    player: Seat,
    among: Filter,
    taken: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let permanents = run.state().permanents().slots();
    let passing = run.scene().passing(permanents, among);
    passing.filter(|slot| run.state().controller(slot) == player) & !taken
}

/// Asks `separator` which of the permanents of `player` that are [`left`] go into the next pile,
/// one at a time until they are done (see CR 700.3a). It may stay empty (see CR 700.3d). The
/// question names those already in a pile, so that the client can leave them out: one of several
/// permanents that are alike may be in a pile while another of them is offered. `places` labels the
/// pile and what is left, or is [`UNLABELLED`].
///
/// `taken` may also hold the first piles that the players in `made` have already made
/// ([`Prompt::after_piles`]), which stay public while later players separate.
pub(super) fn next_pile<L: Layout>(
    run: &mut Run<'_, '_, L>,
    separator: Seat,
    player: Seat,
    among: Filter,
    taken: Bitboard<L::Slot>,
    [to, rest]: [Place; 2],
    made: u8,
) -> Result<Bitboard<L::Slot>, Stop> {
    let count = |state: &State<L>, slots| {
        u16::try_from(state.each_token(slots).count()).unwrap_or(u16::MAX)
    };
    let prompt = Prompt::new(Purpose::SeparateRevealed)
        .part(Part::First)
        .places(to, rest)
        .after_piles(made)
        .count(count(run.state(), left(run, player, among, taken)));
    if !left(run, player, among, taken).is_empty() {
        crate::interpret::note_guess_or_pile(run)?;
    }
    let mut pile = Bitboard::EMPTY;
    // Read again after each pick, which takes one token of a stack out of it.
    loop {
        let left = left(run, player, among, taken | pile);
        if left.is_empty() {
            break;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(among, |resolution| {
            let prompt = prompt.most(count(game.state, left));
            choices::pick_or_end_about(game, resolution, separator, left, prompt, taken | pile)
        })?;
        let Some(slot) = picked else {
            break;
        };
        pile.insert(slot);
    }
    Ok(pile)
}

/// "Starting with you, each player separates all permanents they control into three piles. Then
/// each player chooses one of their piles at random and sacrifices those permanents."
///
/// The players separate in turn order from the ability's controller, as the text says instead of
/// from the active player (see CR 101.4). Each puts every permanent into exactly one pile (see
/// CR 700.3a), by picking the permanents of each pile but the last in turn: the last is what is
/// left. Any pile may be empty (see CR 700.3d), so once nothing is left the rest are, and nothing
/// more is asked. A permanent that is attached to another may be in another pile.
///
/// Only when every player has separated theirs is a pile of each chosen, by one draw from the
/// game's randomness for each player who controls such a permanent. The permanents of the piles
/// chosen are then sacrificed at once.
#[cold]
#[inline(never)]
pub(super) fn sacrifice_random_pile<L: Layout>(
    run: &mut Run<'_, '_, L>,
    piles: usize,
    among: Filter,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let everyone = run.scene().players(Players::EachPlayer);
    let order = run.state().players_in_turn_order_from(run.you(), everyone);
    let mut separated: PerPlayer<L, [Bitboard<L::Slot>; ChoiceEffect::MOST_PILES]> =
        Table::from_fn(|_| [Bitboard::EMPTY; ChoiceEffect::MOST_PILES]);
    for player in order.clone() {
        let mut taken = Bitboard::EMPTY;
        let theirs = &mut separated[player.index()];
        for (index, pile) in theirs.iter_mut().enumerate().take(piles) {
            *pile = if index + 1 == piles {
                left(run, player, among, taken)
            } else {
                next_pile(run, player, player, among, taken, UNLABELLED, 0)?
            };
            taken |= *pile;
        }
    }
    let mut chosen = Bitboard::EMPTY;
    for player in order {
        let theirs = &separated[player.index()][..piles];
        if theirs.iter().all(|pile| pile.is_empty()) {
            continue;
        }
        let game = run.game();
        let last = u32::try_from(piles).unwrap_or(u32::MAX);
        let n = crate::chance::random_number(game.state, game.sink, player, 1, last)?;
        chosen |= theirs[n as usize - 1];
    }
    let permanents = run.state().permanents_in(chosen);
    Ok(sacrifice::carry_out(run, permanents)?)
}
