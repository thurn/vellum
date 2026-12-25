// Generated from the card store by `just card header`: notes go below the end marker.
//! Tivadar of Thorn {1}{W}{W}
//! Legendary Creature — Human Knight, 2/2
//!
//! First strike, protection from red
//! When Tivadar enters, destroy target Goblin.
// End of the generated card header.
// Provisional (unread 8edd94fa41f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TivadarOfThorn
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Goblin),
            ))
            .effect(&destroy(target())),
    ])
    .card();
