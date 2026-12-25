// Generated from the card store by `just card header`: notes go below the end marker.
//! Oteclan Landmark {W}
//! Artifact
//!
//! When this artifact enters, scry 2.
//! Craft with artifact {2}{W} ({2}{W}, Exile this artifact, Exile another artifact you control or
//! an artifact card from your graveyard: Return this card transformed under its owner's control.
//! Craft only as a sorcery.)
//!
//! Oteclan Levitator
//! Artifact Creature — Golem, 1/4
//!
//! Flying
//! Whenever this creature attacks, target attacking creature without flying gains flying until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::OteclanLandmark,
    PrintedShape::OteclanLandmark,
    &[
        Printed::OteclanLandmark.abilities(&[
            when_enters(&scry(you(), 2)),
            Ability::craft(Cost::of(
                mana("{2}{W}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::OteclanLevitator
            .keywords(Keywords::FLYING)
            .abilities(&[whenever_attacks(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])))]),
    ],
);
