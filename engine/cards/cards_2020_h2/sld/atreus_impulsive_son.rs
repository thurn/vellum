// Generated from the card store by `just card header`: notes go below the end marker.
//! Atreus, Impulsive Son {1}{U}{R}
//! Legendary Creature — God Archer, 2/4
//!
//! Reach
//! {3}, {T}: Draw a card for each experience counter you have, then discard a card. Atreus deals 2
//! damage to each opponent.
//! Partner—Father & son (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtreusImpulsiveSon
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::PlayerCounters(Players::You, CounterKind::Experience),
            },
            discard(you(), 1),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ])),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Father & son")),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();
