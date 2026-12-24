// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Shell {1}{B}{G}
//! Creature — Plant Zombie, 3/1
//!
//! Sacrifice this creature: Put a +1/+1 counter on target creature.
//! Dredge 3 (If you would draw a card, you may mill three cards instead. If you do, return this
//! card from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 64114cfada12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingShell
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::replacing(&Replacement::dredge(3)),
    ])
    .card();
