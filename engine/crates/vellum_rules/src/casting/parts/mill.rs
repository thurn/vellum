//! Pays a cost that takes the top cards of the payer's library after every other part of the cost:
//! a mill ([`crate::card::CostPart::Mill`]) puts them into their graveyard, and
//! [`crate::card::CostPart::ExileTop`] exiles them.
//!
//! Implements: none. Pays such a cost last, as the parent module's payment order says.

use vellum_card::{Ability, Behavior, Effect, KeywordEffect};

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Reason, Sink};
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;
use crate::zones::{library, move_all_by};

use super::super::steps::top;

/// Whether `player` can mill `n` cards to pay a cost (see [CR 701.17b]): "the player can't pay
/// a cost that includes milling a number of cards greater than the number of cards in their
/// library."
/// Exiling them asks for as many cards (see CR 118.3).
///
/// [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
#[inline]
pub(crate) fn can_mill<L: Layout>(s: &State<L>, player: Seat, n: u8) -> bool {
    s.library(player).len() >= usize::from(n)
}

/// Mills or exiles the cards the cost of the ability on top of the stack says, once every other part of
/// it is paid (see [CR 601.2h]): "First, they pay all costs that don't involve random elements or
/// moving objects from the library to a public zone, in any order. Then they pay all remaining
/// costs in any order." The mill goes through the effect's own, so what triggers on milled
/// cards sees it.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(super) fn pay_last<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let Some(ability) = entry.ability_in(t) else {
        return Ok(());
    };
    let player = entry.controller();
    if let Some(n) = ability.cost().exiles_top() {
        let reads_exiled = n == 1 && ability.names_paid();
        let cards = library::top(s, player, n.into());
        let game = &mut Game::new(s, t, sink);
        move_all_by(game, player, cards, Zone::Exile, Reason::Exile)?;
        // "The exiled card" (see CR 608.2k): the ability keeps the card it became in exile.
        if reads_exiled
            && let Some(&slot) = s.unstacked(cards).sorted(|card| card).first()
            && s.object(slot).zone() == Zone::Exile
        {
            let card = s.object_ref(slot);
            s.record_paid_object(card);
        }
        return Ok(());
    }
    let Some(n) = ability.cost().mills() else {
        return Ok(());
    };
    let reads_milled = names_milled(ability);
    // Of several milled, as a replacement effect may make it, the one that was on top.
    let top = library::top(s, player, 1);
    crate::actions::mill::mill(&mut Game::new(s, t, sink), player, L::Count::from(n))?;
    // "The milled card" (see CR 701.17c): the ability keeps it where it went, unless that was
    // back into the library, where no effect finds it.
    let left = top & !s.zone(ZoneKey::Of(player, Zone::Library));
    if reads_milled && let Some(&slot) = s.unstacked(left).sorted(|card| card).first() {
        let card = s.object_ref(slot);
        s.record_paid_object(card);
    }
    Ok(())
}

/// Whether the effect of `ability` names the card its cost milled
/// ([`vellum_card::KeywordEffect::ManaOfMilledSymbols`]). Only an ability with a mill cost asks.
fn names_milled(ability: &Ability) -> bool {
    matches!(
        ability.body(),
        Behavior::Data(Effect::Keyword(KeywordEffect::ManaOfMilledSymbols(_)))
    )
}
