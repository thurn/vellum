// Generated from the card store by `just card header`: notes go below the end marker.
//! Adanto Vanguard {1}{W}
//! Creature — Vampire Soldier, 1/1
//!
//! As long as this creature is attacking, it gets +2/+0.
//! Pay 4 life: This creature gains indestructible until end of turn. (Damage and effects that say
//! "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdantoVanguard
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Life(4)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
