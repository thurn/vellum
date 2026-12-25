// Generated from the card store by `just card header`: notes go below the end marker.
//! Inverted Iceberg {1}{U}
//! Artifact
//!
//! When this artifact enters, mill a card, then draw a card. (To mill a card, put the top card of
//! your library into your graveyard.)
//! Craft with artifact {4}{U}{U} ({4}{U}{U}, Exile this artifact, Exile another artifact you
//! control or an artifact card from your graveyard: Return this card transformed under its owner's
//! control. Craft only as a sorcery.)
//!
//! Iceberg Titan
//! Artifact Creature — Golem, 6/6
//!
//! Whenever this creature attacks, you may tap or untap target artifact or creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvertedIceberg,
    PrintedShape::InvertedIceberg,
    &[
        Printed::InvertedIceberg.abilities(&[
            when_enters(&sequence(&[mill(you(), 1), draw(you(), 1)])),
            Ability::craft(Cost::of(
                mana("{4}{U}{U}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::IcebergTitan.abilities(&[whenever_attacks(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        ))
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::CREATURE),
        )))]),
    ],
);
