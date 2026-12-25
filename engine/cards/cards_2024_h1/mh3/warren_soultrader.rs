// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Soultrader {2}{B}
//! Creature — Zombie Goblin Wizard, 3/3
//!
//! Pay 1 life, Sacrifice another creature: Create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::WarrenSoultrader
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::Life(1),
        CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&create_tokens(you(), &TREASURE, 1))])
    .card()
    .creating(&[&TREASURE]);
