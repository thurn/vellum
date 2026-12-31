//! The parts of the cost to turn a permanent face up that are not mana: whether its player can pay
//! them, and paying them.
//!
//! Implements: none. The parent module declares the rules.

use vellum_kernel::reference::Permanent;

use crate::card::{Cost, CostPart, Measure};
use crate::casting::parts;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{FaceUpPayment, PayingObjects, Pending, State};
use crate::table::GameTable;

use super::{pays_megamorph, turned_up};

// See CR 118.3: "A player can't pay a cost without having the necessary resources to pay it fully."
pub(super) fn other_parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    permanent: Permanent<L>,
    cost: Cost,
) -> bool {
    let slot = permanent.slot();
    cost.parts().iter().all(|part| match *part {
        CostPart::Life(amount) => life::can_pay(s, t, player, amount),
        CostPart::PayCounters(kind, _) => {
            parts::counter_parts_fit(s, t, player, kind, || cost.parts().iter())
        }
        CostPart::Chosen(action, chosen) => {
            let Measure::Count(n) = chosen.measure else {
                unreachable!("the card table refuses unsupported morph costs");
            };
            s.each_token(parts::outside_casting(s, t, player, slot, action, &chosen))
                .count()
                >= u64::from(n)
        }
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_) => {
            unreachable!("the card table refuses unsupported morph costs")
        }
    })
}

/// Pays the nonmana parts of the morph cost (CR 702.37e). The object remains face down
/// until the entire cost is paid, and the ability created by turning it up can then trigger.
pub(super) fn pay_other_parts<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    cost: Cost,
    from: u8,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let player = s.controller(slot);
    for (part, &part_cost) in (from..).zip(cost.parts().iter().skip(usize::from(from))) {
        match part_cost {
            CostPart::PayCounters(kind, amount) => {
                parts::pay_player_counters(s, t, sink, player, kind, amount)?;
            }
            CostPart::Life(amount) => {
                life::pay(&mut Game::new(s, t, sink), player, L::Life::from(amount))?;
            }
            CostPart::Chosen(_, chosen) => {
                let Measure::Count(count) = chosen.measure else {
                    unreachable!("the card table refuses unsupported morph costs");
                };
                if count > 0 {
                    let payment = FaceUpPayment::Objects(PayingObjects::start(part, count));
                    s.ask(Pending::TurningFaceUp {
                        slot,
                        cost,
                        payment,
                    });
                    return Ok(());
                }
            }
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForEach(..)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. }
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_) => {
                unreachable!("the card table refuses unsupported morph costs")
            }
        }
    }
    s.settle_question();
    // A mana ability that paid the cost may have sacrificed it.
    if let Some(permanent) = s.permanent(permanent.into()) {
        // CR 702.37b: "As this permanent is turned face up, put a +1/+1 counter on it if its
        // megamorph cost was paid to turn it face up." Put on as it turns, it is there before
        // any ability that triggers on its turning face up.
        if pays_megamorph(s, t, permanent, cost)? {
            // The keyword's static ability puts it, so an effect does.
            let mut game = Game::new(s, t, sink);
            let plus_one = crate::state::CounterKind::PlusOne;
            let by =
                crate::zones::counters::Putter::effect(game.state.controller(permanent.slot()));
            crate::zones::counters::add(&mut game, permanent, plus_one, 1u8.into(), by)?;
        }
        turned_up(s, t, sink, permanent, player, true)?;
    }
    Ok(())
}
