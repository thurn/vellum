//! Keeping as many permanents or cards as an amount says, and losing the rest
//! ([`vellum_card::ChoiceEffect::KeepAmountSacrificeRest`] and
//! [`vellum_card::ChoiceEffect::KeepInHandDiscardRest`]).
//!
//! Implements: none. Delegates APNAP order, discard, and sacrifice rules to their owning modules.

use vellum_card::{Amount, Filter, Players, Prompt, Purpose};

use crate::actions::discard;
use crate::actions::sacrifice::{self, KeepLimit};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// "Each player chooses a number of permanents they control equal to [count], then sacrifices
/// the rest."
#[cold]
#[inline(never)]
pub(super) fn permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let limit = Some(KeepLimit::Exactly(count));
    sacrifice::keep_from(run, players, (among, among), (&[], false), limit)
}

/// "Choose [count] cards in your hand and discard the rest." In turn order each player chooses
/// the cards to keep, then all the others are discarded at the same time (see CR 101.4).
#[cold]
#[inline(never)]
pub(super) fn hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    run.noting_discards(|run| {
        let you = run.you();
        let mut lost = Bitboard::EMPTY;
        for player in run.in_turn_order(players) {
            let state = run.state();
            let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
            if hand.count() <= count
                || rule_change::cant_cause_discard(run.state(), run.scene().t, player, you)
            {
                continue;
            }
            let mut kept = Bitboard::EMPTY;
            for left in (1..=count).rev() {
                let prompt = Prompt::new(Purpose::KeepExactly)
                    .count(u16::try_from(count).unwrap_or(u16::MAX))
                    .most(u16::try_from(left).unwrap_or(u16::MAX));
                let (game, resolution) = run.resolving();
                // Recorded as the card and not its place in the hand, which the other players
                // don't know.
                let offered = hand & !kept;
                kept.insert(choices::pick_shown(
                    game, resolution, player, offered, prompt,
                )?);
            }
            lost |= hand & !kept;
        }
        discard::discard_batch(run, lost)
    })
}
