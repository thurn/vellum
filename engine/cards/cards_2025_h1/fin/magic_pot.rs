// Generated from the card store by `just card header`: notes go below the end marker.
//! Magic Pot {3}
//! Artifact Creature — Goblin Construct, 1/4
//!
//! When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! {2}, {T}: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MagicPot
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&exile(target())),
    ])
    .card()
    .creating(&[&TREASURE]);
