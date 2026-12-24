// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Kaladesh {U}{R}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, create a 1/1 colorless Thopter artifact creature token with flying.
//!
//! Aetherwing, Golden-Scale Flagship
//! Legendary Artifact — Vehicle, */4
//!
//! Flying
//! Aetherwing's power is equal to the number of artifacts you control.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 3ade5fb41bca, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invasion of Kaladesh // Aetherwing, Golden-Scale Flagship
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfKaladesh,
    PrintedShape::InvasionOfKaladesh,
    &[
        Printed::InvasionOfKaladesh.abilities(&[
            Ability::siege(),
            when_enters(&create_tokens(you(), &THOPTER, 1)),
        ]),
        Printed::AetherwingGoldenScaleFlagship
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))))],
                }),
                Ability::crew(1),
            ]),
    ],
)
.creating(&[&THOPTER]);
