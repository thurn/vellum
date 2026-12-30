// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath's Dungeon {2}{B}{B}
//! Enchantment
//!
//! Pay 5 life: Destroy this enchantment. Any player may activate this ability but only during their
//! turn.
//! Discard a card: Target player puts a card from their hand on top of their library. Activate only
//! as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolrathsDungeon
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(5)]))
            .any_player()
            .during_your_turn()
            .effect(&destroy(this())),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&put_back(target_player(), 1)),
    ])
    .card();
