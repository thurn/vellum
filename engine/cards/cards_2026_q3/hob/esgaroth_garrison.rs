// Generated from the card store by `just card header`: notes go below the end marker.
//! Esgaroth Garrison {4}{W}
//! Creature — Human Soldier, */5
//!
//! Esgaroth Garrison's power is equal to the number of creatures you control.
//! When this creature enters, recruit. (Draw a card, then discard a card. If you discarded a
//! nonland card, create a 1/1 white Human Soldier creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HUMAN_SOLDIER, recruit};

pub static CARD: CardDef = Printed::EsgarothGarrison
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        when_enters(&recruit()),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
