// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Blister {1}{R}
//! Sorcery
//!
//! Destroy target nonbasic land unless its controller has Lava Blister deal 6 damage to them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaBlister
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ])))
        .effect(&sequence(&[
            may(its_controller(), &deal_damage_to(its_controller(), 6)),
            if_then(Condition::Not(&Condition::Did), &destroy(target())),
        ]))])
    .card();
