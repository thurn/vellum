// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Animist {2}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks, you may search your library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
//! Equip {2}
// End of the generated card header.
// Provisional (unread cea02ce94200, rulings, ui): `just set debt` says what is left to settle.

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
