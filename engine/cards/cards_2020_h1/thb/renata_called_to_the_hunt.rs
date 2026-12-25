// Generated from the card store by `just card header`: notes go below the end marker.
//! Renata, Called to the Hunt {2}{G}{G}
//! Legendary Enchantment Creature — Demigod, */3
//!
//! Renata's power is equal to your devotion to green. (Each {G} in the mana costs of permanents you
//! control counts toward your devotion to green.)
//! Each other creature you control enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 560c0195dbcf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenataCalledToTheHunt
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Devotion {
                players: Players::You,
                colors: Colors::GREEN,
            })],
        }),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
    ])
    .card();
