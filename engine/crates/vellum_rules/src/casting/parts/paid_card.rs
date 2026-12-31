//! A cost that exiles a card of the payer's graveyard and asks for that card's mana cost
//! ([`CostPart::PaidCardManaCost`]): "Exile a creature card from your graveyard and pay its mana
//! cost".
//!
//! Implements: none. Chooses and pays a cost part of the rules `casting` declares.
//!
//! The total cost is found before any of it is paid (see CR 601.2f and see CR 602.2b), and it holds
//! the mana cost of the card. So the machine asks for the card first ([`CastStep::Reduced`]), and
//! the ability's stack entry keeps it. Its Phyrexian symbols are then asked about as those of any
//! cost are. The card is exiled as the cost is paid, before the mana ([`super::mana_before_parts`]),
//! so that no mana ability can take it first. Only a card whose mana cost can be paid is offered.
//!
//! [`CostPart::PaidCardManaCost`]: vellum_card::CostPart::PaidCardManaCost

use crate::bitboard::Bitboard;
use crate::card::{Ability, Chosen, CostAction, CostPart, Prompt, Words};
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::engine::collapse_in_order;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Reason, Sink};
use crate::state::{CastStep, Casting, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::move_all_by;

use super::super::added_part;
use super::super::costs::{Payability, lock_reduction, total_cost};
use super::super::outlets::simulate;
use super::super::own_mana_cost;
use super::super::phyrexian;
use super::super::steps::{settle_optional_payment, top};
use super::eligibility::candidates_through;
use super::object_picks::link_paid;
use super::paid::{keeps_paid, record_paid};
use super::pay_with_all;
use super::purposes::purpose;

/// Whether `entry` is an ability with such a cost. One test in a game that has none.
#[inline]
pub(in crate::casting) fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::GivesCardAbilities)
        && matches!(entry.item, StackItem::Activated { .. })
        && (entry.ability_in(t)).is_some_and(|ability| ability.cost().is_paid_card_mana_cost())
}

/// The part of the cost of `ability` that exiles the card.
pub(in crate::casting) fn part(ability: &Ability) -> Option<(CostAction, &'static Chosen)> {
    ability.cost().parts().iter().find_map(|part| {
        if let CostPart::Chosen(action, chosen) = part {
            Some((*action, chosen))
        } else {
            None
        }
    })
}

/// The cards in the graveyard of `player` that the cost of `ability`, of the object in `itself`, may
/// exile: those its filter accepts that have a mana cost (see CR 118.6).
pub(in crate::casting) fn cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    ability: &Ability,
    words: Words,
) -> Bitboard<L::Slot> {
    let Some((action, chosen)) = part(ability) else {
        return Bitboard::EMPTY;
    };
    candidates_through(s, t, player, itself, action, chosen, words)
        .filter(|card| !own_mana_cost::has_none(s, t, card))
}

/// The game once `card` of the graveyard of `player` is exiled for the cost, where that may change
/// which mana the player can make: a mana ability may exile cards from there too
/// ([`Capability::CardOutlet`]), and the card is no longer one of them. None in any other game.
#[inline]
pub(in crate::casting) fn exiled_first<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    card: L::Slot,
) -> Result<Option<State<L>>, Full> {
    if !t.can(Capability::CardOutlet) {
        return Ok(None);
    }
    simulate(s, t, |after, sink| {
        let card = Bitboard::single(card);
        let game = &mut Game::new(after, t, sink);
        move_all_by(game, player, card, Zone::Exile, Reason::Exile)
    })
    .map(Some)
}

/// The question of which card to exile, of those whose mana cost the player can pay.
#[cold]
#[inline(never)]
pub(in crate::casting) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let ability = entry.ability_in(t).expect("an ability's entry");
    let source = entry.source().expect("an activated ability's source");
    let (action, chosen) = part(ability).expect("a part that exiles a card");
    let mut able = cards(s, t, c.player, source.slot, ability, s.entry_words(entry));
    // As a cost is found while X is announced: with every Phyrexian symbol still to be paid
    // either way, and the reductions of this cost.
    let trying = Casting {
        step: CastStep::X,
        ..*c
    };
    for card in able.one_per_stack().sorted(|card| card) {
        let mut entry = entry.clone();
        if let StackItem::Activated { paid, .. } = &mut entry.item {
            *paid = Some(s.object_ref(card));
        }
        let trying = added_part::with_paid_card(s, t, &trying, source.slot, ability, card);
        let after = exiled_first(s, t, c.player, card)?;
        let s = after.as_ref().unwrap_or(s);
        let cost = total_cost(s, t, &entry, &trying)?;
        if !Payability::of(s, t, &entry).covers(s, t, &trying, &entry, cost)? {
            able.remove(card);
        }
    }
    let in_order = s.graveyard(c.player).iter().copied();
    let offered = in_order.filter(|&card| able.contains(card));
    Ok(Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse_in_order(s, offered)),
        prompt: Prompt::new(purpose(action, chosen)).most(1),
        about: Bitboard::EMPTY,
        filter: None,
    })
}

/// Keeps the card answered on the ability's stack entry, and goes on to the Phyrexian symbols of its
/// mana cost, or past them. Nothing is exiled yet.
pub(in crate::casting) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let ((Some(Opt::Object(card)), _) | (_, Some(card))) = (option, object) else {
        unreachable!("a card to exile for the cost");
    };
    s.record_paid_object(s.object_ref(card));
    let entry = top(s);
    if let (Some(ability), Some(source)) = (entry.ability_in(t), entry.source()) {
        *c = added_part::with_paid_card(s, t, c, source.slot, ability, card);
    }
    c.step = phyrexian::after_x(s, t, top(s), c.free());
    // The mana is known only now, so what reduces it is found again (see CR 601.2f).
    lock_reduction(s, t, c)?;
    settle_optional_payment(s, t, c)
}

/// Exiles the card chosen for the ability on top of the stack, as its cost is paid. It is still in
/// the graveyard: nothing has been paid or activated since it was chosen.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    chosen: &Chosen,
) -> Result<(), Full> {
    let entry = top(s);
    let (card, player) = (
        entry.paid().expect("the card chosen first"),
        entry.controller(),
    );
    let card = Bitboard::single(card.slot);
    if keeps_paid(t, entry, action, None) {
        record_paid(s, t, sink, action, card)?;
    }
    pay_with_all(s, t, sink, action, chosen, player, card)?;
    link_paid(s, t, sink, action, card)
}
