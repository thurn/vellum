// Generated from the card store by `just card header`: notes go below the end marker.
//! Amethyst Dragon {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste
//!
//! Explosive Crystal {4}{R}
//! Sorcery — Adventure
//!
//! Explosive Crystal deals 4 damage divided as you choose among any number of targets. (Then exile
//! this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 6106894ff154, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AmethystDragon,
    PrintedShape::AmethystDragon,
    &[
        Printed::AmethystDragon.keywords(Keywords::FLYING.union(Keywords::HASTE)),
        Printed::ExplosiveCrystal.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target().range(0, 4))
            .effect(&deal_divided(4))]),
    ],
);
