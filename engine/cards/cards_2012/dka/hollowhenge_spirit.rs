// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowhenge Spirit {3}{W}
//! Creature — Spirit, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying
//! When this creature enters, remove target attacking or blocking creature from combat.
// End of the generated card header.
// Provisional (unread c089785045d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::HollowhengeSpirit
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::RemoveFromCombat(target()),
        )))])
    .card();
