// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspirited Vanguard {4}{G}
//! Creature — Human Soldier, 3/2
//!
//! Whenever this creature enters or attacks, it endures 2. (Put two +1/+1 counters on it or create
//! a 2/2 white Spirit creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

static ENDURE: Effect = Effect::Keyword(&endure(this(), Amount::Fixed(2)));

pub static CARD: CardDef = Printed::InspiritedVanguard
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&ENDURE),
        Ability::triggered(&Trigger::ATTACKS)
            .effect(&ENDURE)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
