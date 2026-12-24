// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Crustacean {2}{U}
//! Creature — Crab, 2/3
//!
//! {6}{U}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it
//! becomes monstrous.)
//! As long as this creature is monstrous, it has hexproof. (It can't be the target of spells or
//! abilities your opponents control.)
// End of the generated card header.
// Provisional (unread a1f1e5909fe2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitteringCrustacean
    .abilities(&[
        Ability::activated(Cost::mana(mana("{6}{U}"))).effect(&monstrosity(4)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card();
