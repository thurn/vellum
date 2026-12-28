// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverse Damage {1}{W}{W}
//! Instant
//!
//! The next time a source of your choice would deal damage to you this turn, prevent that damage.
//! You gain life equal to the damage prevented this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverseDamage
    .abilities(&[
        Ability::spell().effect(&prevent_next_from_chosen_source_then(1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;
    const PLAINS: &[&str] = &[Card::Plains, Card::Plains, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A chosen Lightning Bolt's damage is prevented and gained as life")
            .interaction(&[BOLT])
            .battlefield(P0, PLAINS)
            .hand(P0, &[Card::ReverseDamage])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(Card::ReverseDamage),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                ME.life(23),
            ]),
        Scenario::new("Damage that can't be prevented is dealt and gains no life")
            .interaction(&[BOLT, Card::SpiderPunk])
            .battlefield(P0, PLAINS)
            .hand(P0, &[Card::ReverseDamage])
            .battlefield(P1, &[Card::Mountain, Card::SpiderPunk])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(Card::ReverseDamage),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                ME.life(17),
            ]),
    ];
}
