// Generated from the card store by `just card header`: notes go below the end marker.
//! Cultivator Drone {2}{U}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! {T}: Add {C}. Spend this mana only to cast a colorless spell, activate an ability of a colorless
//! permanent, or pay a cost that contains {C}. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COLORLESS_OR_C: ManaRestriction = ManaRestriction {
    cast: Filter::Colorless,
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOrColorlessCost(&Filter::Colorless),
    rider: None,
};

pub static CARD: CardDef = Printed::CultivatorDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&COLORLESS_OR_C)
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRONE: &str = Card::CultivatorDrone;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cultivator Drone's mana casts a colorless spell")
            .interaction(&[Card::SeersLantern])
            .battlefield(P0, &[DRONE, DRONE, DRONE])
            .hand(P0, &[Card::SeersLantern])
            .actions(&[
                ME.casts(Card::SeersLantern),
                ME.tapped(DRONE, 3),
                Resolve,
                ME.controls(Card::SeersLantern, 1),
            ]),
        // The Islands pay the {2} too, though two Drones could have if Divination were colorless.
        Scenario::new("Cultivator Drone's mana does not cast a colored spell")
            .interaction(&[Card::Divination])
            .battlefield(
                P0,
                &[DRONE, DRONE, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::Divination])
            .library(P0, &[Card::Plains, Card::Mountain])
            .actions(&[
                ME.casts(Card::Divination),
                ME.tapped(DRONE, 0),
                ME.tapped(Card::Island, 3),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        // Mind Stone's {1} has no {C} in it, but Mind Stone is a colorless permanent.
        Scenario::new("Cultivator Drone's mana activates a colorless permanent's ability")
            .interaction(&[Card::MindStone])
            .battlefield(P0, &[DRONE, Card::MindStone])
            .library(P0, &[Card::Plains])
            .actions(&[
                ME.activates(Card::MindStone, 1),
                ME.tapped(DRONE, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 1),
            ]),
        // Utter Insignificance is blue, so only the {C} in its {2}{C} lets the Drones pay, and
        // they pay the {2} as well.
        Scenario::new("Cultivator Drone's mana pays all of a cost that contains {C}")
            .interaction(&[Card::UtterInsignificance])
            .battlefield(P0, &[DRONE, DRONE, DRONE, Card::Island, Card::Island])
            .hand(P0, &[Card::UtterInsignificance])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::UtterInsignificance),
                ME.targets(Prop::Vanilla),
                ME.tapped(DRONE, 0),
                Resolve,
                ME.activates(Card::UtterInsignificance, 2),
                ME.tapped(DRONE, 3),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
