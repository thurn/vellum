// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion Vanguard {1}{B}
//! Creature — Vampire Soldier, 2/2
//!
//! {1}, Sacrifice another creature: This creature explores. (Reveal the top card of your library.
//! Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature,
//! then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 18a9a8fbb18a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionVanguard
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&explore(this()))])
    .card();
