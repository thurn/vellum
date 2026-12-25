// Generated from the card store by `just card header`: notes go below the end marker.
//! Triarch Praetorian {1}{B}
//! Artifact Creature — Necron, 2/1
//!
//! Flying
//! Dynastic Codes — When this creature enters from a graveyard, you draw two cards and you lose 2
//! life.
//! Unearth {4}{B} ({4}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread f3d48e515d4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TriarchPraetorian
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
                    vellum_card::Subject::This,
                )
            },
        )
        .says_you()
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)])),
        Ability::unearth(mana("{4}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Dynastic Codes")])
    .card();
