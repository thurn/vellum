// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Order of Jarkeld {2}{W}{W}
//! Creature — Human Knight, 1+*/1+*
//!
//! As this creature enters, choose an opponent.
//! Lost Order of Jarkeld's power and toughness are each equal to 1 plus the number of creatures the
//! chosen player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const POWER: Amount = Amount::Plus(
    1,
    &Amount::Count(&permanents(Filter::All(&[
        creature(),
        Filter::Whose(&Players::Chosen),
    ]))),
);

pub static CARD: CardDef = Printed::LostOrderOfJarkeld
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&POWER, &POWER)],
        }),
    ])
    .card();
