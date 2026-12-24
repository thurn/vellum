// Generated from the card store by `just card header`: notes go below the end marker.
//! Myconid Spore Tender {3}{G}
//! Creature — Fungus, 4/1
//!
//! Infesting Spores — When this creature enters, destroy up to one target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 303b54abc420, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyconidSporeTender
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .flavor_words(&[FlavorWord::new(0, "Infesting Spores")])
    .card();
