// Generated from the card store by `just card header`: notes go below the end marker.
//! Yedora, Grave Gardener {4}{G}
//! Legendary Creature — Treefolk Druid, 5/5
//!
//! Whenever another nontoken creature you control dies, you may return it to the battlefield face
//! down under its owner's control. It's a Forest land. (It has no other types or abilities.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_CREATURE: Filter = Filter::All(&[Filter::Not(&Filter::Token), creature(), yours()]);

pub static CARD: CardDef = Printed::YedoraGraveGardener
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        vellum_card::Subject::Another(NONTOKEN_CREATURE),
    ))
    .effect(&may(
        you(),
        &Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ReturnFaceDownLand {
                cards: Objects::TriggeredOnIn(Zone::Graveyard),
                subtype: Subtype::Forest,
            },
        )),
    ))])
    .card();
