// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Cave {3}{U}{U}
//! Enchantment
//!
//! Whenever a player casts a spell, any other player may pay that spell's mana cost. If a player
//! does, counter the spell. (Mana cost includes color.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IceCave
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::EachPlayer, Filter::Any) }).effect(
            &Effect::FirstToPay {
                players: Players::EachOther(&Players::ThatPlayer),
                cost: Cost::part(&CostPart::ItsManaCost),
                paid: &counter(Objects::TriggeredOn),
                unpaid: &sequence(&[]),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAVE: &str = Card::IceCave;
    const BOLT: &str = Card::LightningBolt;
    const TORCH: &str = Card::KaerveksTorch;
    const LANDS: &[&str] = &[Card::Mountain; 3];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ice Cave lets the other player pay a spell's mana cost to counter it")
            .interaction(&[BOLT])
            .battlefield(P0, &[CAVE, Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                THEM.life(20),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
        Scenario::new("Ice Cave leaves a spell nobody pays for")
            .interaction(&[BOLT])
            .battlefield(P0, &[CAVE, Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.no(),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Ice Cave asks for colored mana, so two Islands can't pay for a Bolt")
            .interaction(&[BOLT])
            .battlefield(P0, &[CAVE, Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Ice Cave's price holds the X announced for the spell")
            .interaction(&[TORCH])
            .battlefield(P0, &[CAVE, Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[TORCH])
            .battlefield(P1, LANDS)
            .actions(&[
                ME.casts(TORCH),
                ME.x(2),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                THEM.life(20),
                ME.has(Zone::Graveyard, TORCH, 1),
            ]),
        Scenario::new("Ice Cave asks the next player once one declines")
            .seats(3)
            .interaction(&[BOLT])
            .battlefield(P0, &[CAVE, Card::Mountain])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[Card::Mountain])
            .battlefield(P2, &[Card::Mountain])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.no(),
                Player(P2).yes(),
                THEM.life(20),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
    ];
}
