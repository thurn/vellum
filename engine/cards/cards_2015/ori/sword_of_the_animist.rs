// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Animist {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks, you may search your library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
//! Equip {2}
// End of the generated card header.
// Phase draft cea02ce94200: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordOfTheAnimist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();
