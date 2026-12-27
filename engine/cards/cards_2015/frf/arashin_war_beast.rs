// Generated from the card store by `just card header`: notes go below the end marker.
//! Arashin War Beast {5}{G}{G}
//! Creature — Beast, 6/6
//!
//! Whenever this creature deals combat damage to one or more blocking creatures, manifest the top
//! card of your library. (Put it onto the battlefield face down as a 2/2 creature. Turn it face up
//! any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

/// "One or more blocking creatures".
static BLOCKERS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]);

pub static CARD: CardDef = Printed::ArashinWarBeast
    .abilities(&[Ability::triggered(&Trigger::deals_damage_to_one_or_more(
        Subject::This,
        Dealing::Combat,
        &BLOCKERS,
    ))
    .effect(&Effect::manifest_top(&Players::You, 1))])
    .card();
