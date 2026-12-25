// Generated from the card store by `just card header`: notes go below the end marker.
//! Oketra's Avenger {1}{W}
//! Creature — Human Warrior, 3/1
//!
//! You may exert this creature as it attacks. When you do, prevent all combat damage that would be
//! dealt to it this turn. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 77cc3e98454f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OketrasAvenger
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&prevent_damage(
            Recipients::Permanents(this()),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        )),
    ])
    .card();
