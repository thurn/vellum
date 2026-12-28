// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Influence {1}{R}
//! Instant
//!
//! Counter target instant or sorcery spell unless its controller has Molten Influence deal 4 damage
//! to them.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenInfluence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        ))
        .effect(&sequence(&[
            may(its_controller(), &deal_damage_to(its_controller(), 4)),
            if_then(Condition::Not(&Condition::Did), &counter(target())),
        ]))])
    .card();
