// Generated from the card store by `just card header`: notes go below the end marker.
//! Naked Singularity {5}
//! Artifact
//!
//! Cumulative upkeep {3} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! If tapped for mana, Plains produce {R}, Islands produce {G}, Swamps produce {W}, Mountains
//! produce {U}, and Forests produce {B} instead of any other type.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NakedSingularity
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{3}"))),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Plains),
            to: ManaColor::Red,
        }),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Island),
            to: ManaColor::Green,
        }),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Swamp),
            to: ManaColor::White,
        }),
        Ability::mana_change(&ManaChange::ReplaceType {
            tapped: Filter::Subtype(Subtype::Mountain),
            to: ManaColor::Blue,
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

    const SINGULARITY: &str = Card::NakedSingularity;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each basic land type makes the color that the card says")
                .interaction(&[Card::LightningBolt])
                .battlefield(
                    P0,
                    &[SINGULARITY, Card::Mountain, Card::Mountain, Card::Forest],
                )
                .hand(P0, &[Card::Counterspell])
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Plains])
                .library(P0, &[Card::Swamp; 8])
                .library(P1, &[Card::Swamp; 8])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.targets_player(ME),
                    ME.casts(Card::Counterspell),
                    Resolve,
                    ME.life(20),
                    ME.tapped(Card::Mountain, 2),
                    ME.tapped(Card::Forest, 0),
                ]),
        ];
}
