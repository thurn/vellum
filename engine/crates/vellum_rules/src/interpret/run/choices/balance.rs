//! Balancing lands, creatures, and hands to the fewest held by any player
//! ([`vellum_card::ChoiceEffect::BalanceToFewest`]).
//!
//! Implements: none. Delegates APNAP order, discard, and sacrifice rules to their owning modules.

use vellum_card::{Players, Prompt, Purpose, Types};

use crate::actions::{discard, sacrifice};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::{layers, rule_change};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// "Each player chooses a number of lands they control equal to the number of lands controlled by
/// the player who controls the fewest, then sacrifices the rest. Players sacrifice creatures and
/// discard cards the same way."
///
/// Each step follows turn order (see CR 101.4): in APNAP order each player makes their choices, then all unchosen
/// permanents are sacrificed (or all chosen cards are discarded) at the same time. Layers are
/// refreshed between steps so continuous effects from sacrificed lands or creatures no longer
/// apply to the next step.
#[cold]
#[inline(never)]
pub(super) fn balance_to_fewest<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let mut result = Outcome::NOTHING;
    for card_type in [Types::LAND, Types::CREATURE] {
        let outcome = balance_permanents(run, card_type)?;
        result = result.with(outcome)?;
        let game = run.game();
        layers::refresh(game.state, game.table, game.sink)?;
    }
    let discarded = balance_hands(run)?;
    Ok(result.with(discarded)?)
}

fn balance_permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card_type: Types,
) -> Result<Outcome<L>, Stop> {
    let players: Vec<Seat> = run.in_turn_order(Players::EachPlayer).collect();
    if players.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let pool_of = |run: &Run<'_, '_, L>, player: Seat| {
        let state = run.state();
        let table = run.scene().t;
        state.permanents().slots().filter(|slot| {
            state.controller(slot) == player && state.types(table, slot).intersects(card_type)
        })
    };
    let min_count = players
        .iter()
        .map(|&player| run.state().count_objects(pool_of(run, player)))
        .min()
        .unwrap_or(0);
    let keep = u16::try_from(min_count).unwrap_or(u16::MAX);
    let you = run.you();
    let mut to_sacrifice = Bitboard::EMPTY;
    for player in players {
        let pool = pool_of(run, player);
        let total = run.state().count_objects(pool);
        if total <= min_count {
            continue;
        }
        if rule_change::cant_cause_sacrifice(run.state(), run.scene().t, player, you) {
            continue;
        }
        let mut kept = Bitboard::EMPTY;
        for left in (1..=keep).rev() {
            let prompt = Prompt::new(Purpose::KeepExactly).count(keep).most(left);
            let offered = pool & !kept;
            let (game, resolution) = run.resolving();
            kept.insert(choices::pick(game, resolution, player, offered, prompt)?);
        }
        to_sacrifice |= pool & !kept;
    }
    if to_sacrifice.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let permanents = run.state().permanents_in(to_sacrifice);
    Ok(sacrifice::carry_out(run, permanents)?)
}

fn balance_hands<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let players: Vec<Seat> = run.in_turn_order(Players::EachPlayer).collect();
    if players.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let hand_of = |run: &Run<'_, '_, L>, player: Seat| {
        run.state()
            .only_cards(run.state().zone(ZoneKey::Of(player, Zone::Hand)))
    };
    let min_hand = players
        .iter()
        .map(|&player| hand_of(run, player).count())
        .min()
        .unwrap_or(0);
    let you = run.you();
    let mut to_discard = Bitboard::EMPTY;
    for player in players {
        let hand = hand_of(run, player);
        let count = hand.count();
        if count <= min_hand {
            continue;
        }
        if rule_change::cant_cause_discard(run.state(), run.scene().t, player, you) {
            continue;
        }
        let excess = count - min_hand;
        let (game, resolution) = run.resolving();
        let chosen = discard::choose_cards(game, resolution, player, excess, Bitboard::EMPTY)?;
        to_discard |= chosen;
    }
    if to_discard.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    discard::discard_batch(run, to_discard)
}
