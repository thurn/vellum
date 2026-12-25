// Generated from the card store by `just card header`: notes go below the end marker.
//! Domesticated Hydra {2}{G}{G}
//! Creature — Hydra, 3/3
//!
//! {X}{G}{G}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and
//! it becomes monstrous.)
//! As long as this creature is monstrous, it has trample.
// End of the generated card header.
// Provisional (unread 2f1b905a3dd0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DomesticatedHydra
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{G}{G}{G}")))
            .effect(&Effect::Monstrosity(Amount::X)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
