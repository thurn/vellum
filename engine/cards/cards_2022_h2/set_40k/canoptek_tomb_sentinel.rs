// Generated from the card store by `just card header`: notes go below the end marker.
//! Canoptek Tomb Sentinel {4}
//! Artifact Creature — Insect, 4/3
//!
//! Vigilance
//! Exile Cannon — When this creature enters from a graveyard, exile up to one target nonland
//! permanent.
//! Unearth {7} ({7}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Provisional (unread 5919e0eba112, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanoptekTombSentinel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::EntersFrom(Zone::Graveyard),
                    vellum_card::Subject::This,
                )
            },
        )
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&exile(target())),
        Ability::unearth(mana("{7}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Exile Cannon")])
    .card();
