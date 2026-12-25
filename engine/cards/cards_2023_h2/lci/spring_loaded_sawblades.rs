// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring-Loaded Sawblades {1}{W}
//! Artifact
//!
//! Flash
//! When this artifact enters, it deals 5 damage to target tapped creature an opponent controls.
//! Craft with artifact {3}{W} ({3}{W}, Exile this artifact, Exile another artifact you control or
//! an artifact card from your graveyard: Return this card transformed under its owner's control.
//! Craft only as a sorcery.)
//!
//! Bladewheel Chariot
//! Artifact — Vehicle, 5/5
//!
//! Tap two other untapped artifacts you control: This Vehicle becomes an artifact creature until
//! end of turn.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAP_TWO_OTHER_ARTIFACTS: Chosen = Chosen {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]),
    other: true,
    measure: Measure::Count(2),
};

pub static CARD: CardDef = card_with_shape(
    Card::SpringLoadedSawblades,
    PrintedShape::SpringLoadedSawblades,
    &[
        Printed::SpringLoadedSawblades
            .keywords(Keywords::FLASH)
            .abilities(&[
                when_enters(&Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                })
                .target(&TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Tapped,
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                Ability::craft(Cost::of(
                    mana("{3}{W}"),
                    &CostPart::craft(Chosen::materials(
                        Filter::Types(Types::ARTIFACT),
                        Measure::Count(1),
                    )),
                )),
            ]),
        Printed::BladewheelChariot.abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                TAP_TWO_OTHER_ARTIFACTS,
            )]))
            .effect(&modify(
                this(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            )),
            Ability::crew(1),
        ]),
    ],
);
