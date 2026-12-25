// Generated from the card store by `just card header`: notes go below the end marker.
//! Spartan Veteran {R}
//! Creature — Human Soldier, 1/1
//!
//! During your turn, this creature has first strike. (It deals combat damage before creatures
//! without first strike.)
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 92a90d85e801, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpartanVeteran
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
