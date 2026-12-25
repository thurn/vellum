// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvaging Station {6}
//! Artifact
//!
//! {T}: Return target noncreature artifact card with mana value 1 or less from your graveyard to
//! the battlefield.
//! Whenever a creature dies, you may untap this artifact.
// End of the generated card header.
// Provisional (unread b14906e78b92, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvagingStation
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(1),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
