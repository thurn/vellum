//! Choosing who gets the mana of an outlet activated in the middle of a payment, as "{T}: Choose a
//! player. That player adds one mana of any color they choose." asks. The payer is offered
//! themselves while some color the outlet may add keeps the rest of the cost payable, and then
//! picks among those colors. Every other player is offered while the cost is payable without the
//! mana, and picks any color.
//!
//! No payment takes such an option by itself ([`gives_mana`]).
//!
//! Implements: none. Chooses who gets an outlet's mana during a payment (CR 605.3a).

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{ChosenKind, ManaColor};
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::mana::{Made, Outlet};
use crate::replacement::answer;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::layout::PaymentCost;

use super::{Keeps, color_decision, color_of, kinds, outcome_keeping};

/// Whether `option` activates a mana ability whose controller chooses who gets its mana. Nothing
/// takes such an option for a player, even where it is the only one.
pub(crate) fn gives_mana<L: Layout>(s: &State<L>, t: &GameTable, option: Opt<L>) -> bool {
    let Opt::Activate { slot, ability } = option else {
        return false;
    };
    t.can(Capability::ManaOutlet)
        && (s.abilities(t, slot)).any(|(id, a)| id == ability && a.is_for_chosen_player())
}

/// Whether `d`, a decision with one option, is a payment whose option is [`gives_mana`]'s, which
/// its player is still asked about.
#[inline]
pub(crate) fn asks_to_give<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> bool {
    matches!(
        d.kind,
        DecisionKind::PaymentPlan | DecisionKind::ManaPayment
    ) && t.can(Capability::ManaOutlet)
        && (d.candidates.option(crate::decision::Choice(0)))
            .is_some_and(|option| gives_mana(s, t, option))
}

/// The colors, a bit per [`crate::card::ManaColor`], that `player` may choose for the mana of
/// outlet `o`, its cost taking the objects in `paid`, with `cost` still payable after. The payer
/// needs the color, and the color of another player's mana is nothing to the payment.
#[allow(clippy::too_many_arguments)]
fn colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    player: Seat,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<u8, Full> {
    let mut out = 0;
    for color in kinds(o) {
        let made = Made::one(color).given_to(player);
        let keeps = outcome_keeping(s, t, o, paid, made, cost, keeps)?.is_some();
        if player != s.controller(o.slot) {
            return Ok(if keeps { o.kinds() } else { 0 });
        }
        if keeps {
            out |= 1 << color.index();
        }
    }
    Ok(out)
}

/// Whether some player can get the mana of outlet `o` with `cost` still payable after.
pub(super) fn any<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<bool, Full> {
    for player in s.players_in_turn_order_from(s.controller(o.slot), s.players()) {
        if colors(s, t, o, paid, player, cost, keeps)? != 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Asks `asked`, who pays, who gets the mana of outlet `o`, and that player for its color, each answer
/// leaving `cost` payable. A question with one answer is not asked.
#[allow(clippy::too_many_arguments)]
pub(super) fn choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    asked: Seat,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<Made, Full> {
    let about = Bitboard::single(o.slot);
    let mut offered = PlayerSet::NOBODY;
    for player in s.players_in_turn_order(s.players()) {
        if colors(s, t, o, paid, player, cost, keeps)? != 0 {
            offered.insert(player);
        }
    }
    let among = (ChosenKind::Player, offered);
    let d = catalog::player_decision_among(s, asked, among, about)?
        .expect("an outlet offered has a player to give its mana to");
    let chosen = catalog::player_value(d.candidates.option(answer(s, sink, &d)?));
    let ChosenValue::Player(player) = chosen else {
        unreachable!("a player among the players offered");
    };
    let colors = colors(s, t, o, paid, player, cost, keeps)?;
    // "A player of your choice adds {C}." Colorless is no color (see CR 105.1), so nobody chooses.
    let color = if colors == 1 << ManaColor::Colorless.index() {
        ManaColor::Colorless
    } else {
        let d = color_decision(t, player, colors, about)?;
        color_of(d.candidates.option(answer(s, sink, &d)?))
    };
    Ok(Made::one(color).given_to(player))
}
