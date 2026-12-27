// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Firebrand {3}{R}
//! Creature — Elemental Warrior, 5/2
//!
//! This creature has haste as long as a Warrior card is in your graveyard.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulFirebrand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(exists(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Warrior),
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
