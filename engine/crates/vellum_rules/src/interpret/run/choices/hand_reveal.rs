//! Hand and top-of-library reveal choices: revealing any number of matching cards from your hand
//! ([`vellum_card::ChoiceEffect::MayRevealAnyNumberFromHand`]) and revealing a player's hand and
//! the top card of their library to put one on the bottom
//! ([`vellum_card::ChoiceEffect::RevealHandAndTopChooseBottom`]).
//!
//! Implements: none. Delegates revealing, choices, and library rules to their owning modules.

use vellum_card::{Filter, Players, Prompt, Purpose, Zone};
use vellum_kernel::zone::Place;

use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::ZoneKey;
use crate::zones::library;

/// "You may reveal X [filter] cards in your hand": the ability's controller picks zero or more
/// matching cards from their hand (see CR 608.2d) and reveals them all (see CR 701.20a). The outcome is
/// the revealed cards, so `Condition::Did` is true when at least one card was revealed and
/// `Amount::ThatMany` counts them (see CR 608.2h).
#[cold]
#[inline(never)]
pub(super) fn may_reveal_from_hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let hand = run
        .state()
        .only_cards(run.state().zone(ZoneKey::Of(you, Zone::Hand)));
    let matching = run.scene().passing(hand, filter);
    if matching.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut revealed = Bitboard::EMPTY;
    let mut left = matching;
    while !left.is_empty() {
        let most = u16::try_from(run.state().unstacked(left).count()).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::RevealAsEnters).most(most);
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(filter, |resolution| {
            choices::pick_or_end(game, resolution, you, left, prompt)
        })?;
        let Some(card) = picked else {
            break;
        };
        left.remove(card);
        revealed.insert(card);
    }
    if revealed.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    for slot in run.state().unstacked(revealed).sorted(|slot| slot) {
        // Hold the chosen cards up together for the revealing player too (see CR 701.20a).
        let game = run.game();
        game.state.reveal_from_look(game.sink, you, slot);
    }
    Ok(Outcome::acted_on(run.state(), revealed))
}

/// "Target player reveals their hand and the top card of their library. You choose a card revealed
/// this way. That player puts the chosen card on the bottom of their library."
///
/// Both the hand and the top card of the library are revealed (see CR 701.20a, see CR 401.2) before the
/// controller chooses one card from the combined pool (see CR 608.2d). That player then puts the
/// chosen card on the bottom of their library.
#[cold]
#[inline(never)]
pub(super) fn hand_and_top_choose_bottom<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(target) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let hand = run
        .state()
        .only_cards(run.state().zone(ZoneKey::Of(target, Zone::Hand)));
    let mut pool = hand;
    if let Some(top) = run.state().library_cards_from_top(target).next() {
        pool.insert(top);
    }
    if pool.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    for slot in run.state().unstacked(pool).sorted(|slot| slot) {
        reveal(run.game(), target, slot);
    }
    let you = run.you();
    let prompt = Prompt::new(Purpose::PutOnBottom);
    let (game, resolution) = run.resolving();
    let chosen = choices::pick(game, resolution, you, pool, prompt)?;
    let chosen_ref = game.state.object_ref(chosen);
    library::put_into(game, target, chosen_ref, Place::Bottom)?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(chosen)))
}
