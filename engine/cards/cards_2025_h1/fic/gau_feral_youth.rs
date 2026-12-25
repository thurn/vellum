// Generated from the card store by `just card header`: notes go below the end marker.
//! Gau, Feral Youth {1}{R}
//! Legendary Creature — Human Berserker, 2/2
//!
//! Rage — Whenever Gau attacks, put a +1/+1 counter on it.
//! At the beginning of each end step, if a card left your graveyard this turn, Gau deals damage
//! equal to its power to each opponent.
// End of the generated card header.
// Provisional (unread 062ec9621526, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GauFeralYouth
    .abilities(&[
        whenever_attacks(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Rage")])
    .card();
