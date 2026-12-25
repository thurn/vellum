// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathleaper, Terror Weapon {2}{R}{G}
//! Legendary Creature — Tyranid, 3/3
//!
//! Flash
//! Haste
//! Flesh Hooks — Creatures you control that entered this turn have double strike.
// End of the generated card header.
// Provisional (unread 0477c6770402, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathleaperTerrorWeapon
    .keywords(Keywords::FLASH.union(Keywords::HASTE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::EnteredThisTurn,
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Flesh Hooks")])
    .card();
