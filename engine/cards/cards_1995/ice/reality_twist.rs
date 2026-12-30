// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Twist {U}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep {1}{U}{U} (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! If tapped for mana, Plains produce {R}, Swamps produce {G}, Mountains produce {W}, and Forests
//! produce {B} instead of any other type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityTwist
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}{U}{U}"))),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Plains),
            to: ManaColor::Red,
        }),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Swamp),
            to: ManaColor::Green,
        }),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Mountain),
            to: ManaColor::White,
        }),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Forest),
            to: ManaColor::Black,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWIST: &str = Card::RealityTwist;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Islands still make blue mana, and Plains make red")
                .interaction(&[Card::LightningBolt])
                .battlefield(P0, &[TWIST, Card::Island, Card::Island, Card::Plains])
                .hand(P0, &[Card::LightningBolt])
                .library(P0, &[Card::Swamp; 8])
                .library(P1, &[Card::Swamp; 8])
                .actions(&[
                    ME.casts(Card::LightningBolt),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                    ME.tapped(Card::Plains, 1),
                    ME.tapped(Card::Island, 0),
                ]),
        ];
}
