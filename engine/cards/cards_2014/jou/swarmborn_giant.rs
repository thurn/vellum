// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarmborn Giant {2}{G}{G}
//! Creature — Giant, 6/6
//!
//! When you're dealt combat damage, sacrifice this creature.
//! {4}{G}{G}: Monstrosity 2. (If this creature isn't monstrous, put two +1/+1 counters on it and it
//! becomes monstrous.)
//! As long as this creature is monstrous, it has reach.
// End of the generated card header.
// Provisional (unread 4faea83049fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmbornGiant
    .abilities(&[
        Ability::triggered(&Trigger::player_dealt_damage(Players::You, true))
            .effect(&sacrifice(this())),
        Ability::activated(Cost::mana(mana("{4}{G}{G}"))).effect(&monstrosity(2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
    ])
    .card();
