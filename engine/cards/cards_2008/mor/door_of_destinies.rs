// Generated from the card store by `just card header`: notes go below the end marker.
//! Door of Destinies {4}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Whenever you cast a spell of the chosen type, put a charge counter on this artifact.
//! Creatures you control of the chosen type get +1/+1 for each charge counter on this artifact.
// End of the generated card header.
// Provisional (unread a4863f022692, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoorOfDestinies
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Chosen(ChosenKind::CreatureType)) },
        )
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Charge),
                &Amount::Counters(Objects::This, CounterKind::Charge),
                PtSigns::Plus,
            )],
        }),
    ])
    .card();
