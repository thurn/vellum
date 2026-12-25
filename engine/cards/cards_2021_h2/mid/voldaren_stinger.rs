// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Stinger {R}
//! Creature — Vampire Warrior, 1/1
//!
//! This creature has first strike as long as it's attacking.
//! {2}{R}: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread e466fa12fcd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoldarenStinger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
