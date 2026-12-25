// Generated from the card store by `just card header`: notes go below the end marker.
//! Mona Lisa, Ever Adaptable {3}{G}
//! Legendary Creature — Lizard Mutant, 4/4
//!
//! Whenever a player casts a creature spell, you create a Mutagen token. (It's an artifact with
//! "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a
//! sorcery.")
// End of the generated card header.
// Provisional (unread bb524ce4fbc3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::MonaLisaEverAdaptable
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Types(Types::CREATURE),
    ))
    .effect(&create_tokens(you(), &MUTAGEN, 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&MUTAGEN]);
