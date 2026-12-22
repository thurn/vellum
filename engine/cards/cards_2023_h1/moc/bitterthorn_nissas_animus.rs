// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitterthorn, Nissa's Animus {3}
//! Legendary Artifact — Equipment
//!
//! Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token,
//! then attach this to it.)
//! Equipped creature gets +1/+1.
//! Whenever equipped creature attacks, you may search your library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
//! Equip {3}
// End of the generated card header.
// Phase draft 90503a6cdcb6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::BitterthornNissasAnimus
    .abilities(&[
        living_weapon(),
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
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
