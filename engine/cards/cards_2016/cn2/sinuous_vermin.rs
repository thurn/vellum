// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinuous Vermin {1}{B}
//! Creature — Rat Horror, 2/2
//!
//! {3}{B}{B}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! As long as this creature is monstrous, it has menace. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Phase draft eff22657e67a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinuousVermin
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{B}{B}"))).effect(&monstrosity(3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();
