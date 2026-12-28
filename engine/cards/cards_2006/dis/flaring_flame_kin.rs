// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaring Flame-Kin {2}{R}
//! Creature — Elemental Warrior, 2/2
//!
//! As long as this creature is enchanted, it gets +2/+2, has trample, and has "{R}: This creature
//! gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlaringFlameKin
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            Filter::Enchanted { ours: false },
        )),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::grant(0),
        ],
    })])
    .grants(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
