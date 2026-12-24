// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man, Master of Machines {2}{U}{R}
//! Legendary Artifact Creature — Human Hero, 1/4
//!
//! Flying, vigilance
//! Iron Man gets +1/+0 for each other artifact you control.
//! Whenever Iron Man attacks, if an artifact entered the battlefield under your control this turn,
//! draw a card.
// End of the generated card header.
// Provisional (unread 579e1847a19f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronManMasterOfMachines
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
