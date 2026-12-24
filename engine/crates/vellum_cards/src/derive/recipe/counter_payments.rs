//! The counters players start with, for a card that asks for a payment of counters.

use std::cell::RefCell;

use vellum_card::{Behavior, CardDef, CostPart, Effect};
use vellum_scenario::Counters;

use super::players;

/// The counters each possible payer starts with for a payment of any amount of them.
const ANY_AMOUNT_SETUP: u8 = 3;

/// Give each possible payer enough of each kind for the largest payment that an effect offers,
/// whether optional or in place of what it would do ("unless you pay"), that
/// the card can ask for. Other openings start with no counters, so a card that
/// earns counters or skips an unaffordable payment can also show that path.
pub(in crate::derive) fn counter_payment_setup(def: &CardDef) -> [&'static [Counters]; 2] {
    let counts = RefCell::new([Vec::<Counters>::new(), Vec::new()]);
    for ability in def
        .faces
        .iter()
        .flat_map(|f| f.abilities.iter().chain(f.grants))
    {
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|instruction| {
                let payment = match *instruction {
                    Effect::MayPay { player, cost } | Effect::Unless { player, cost, .. } => {
                        match *cost.parts() {
                            [CostPart::PayCounters(kind, count)] => Some((player, kind, count)),
                            // Enough for a small mana value, the amount a card asks for.
                            [CostPart::PayCountersFor(kind, _)] => {
                                Some((player, kind, ANY_AMOUNT_SETUP))
                            }
                            _ => None,
                        }
                    }
                    // Enough for a choice among several amounts, short of every mana value.
                    Effect::MayPayAnyCounters { player, kind } => {
                        Some((player, kind, ANY_AMOUNT_SETUP))
                    }
                    _ => None,
                };
                if let Some((player, kind, count)) = payment
                    && count > 0
                {
                    for &player in players(player) {
                        let counters = &mut counts.borrow_mut()[player.index()];
                        if let Some(existing) = counters.iter_mut().find(|c| c.kind == kind) {
                            existing.count = existing.count.max(count);
                        } else {
                            counters.push(Counters { kind, count });
                        }
                    }
                }
                false
            });
        }
    }
    counts
        .into_inner()
        .map(|c| if c.is_empty() { &[][..] } else { &*c.leak() })
}
