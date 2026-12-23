// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonious Grovestrider {3}{G}{G}
//! Creature — Beast, */*
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Harmonious Grovestrider's power and toughness are each equal to the number of lands you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::HarmoniousGrovestrider
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&LANDS_YOU_CONTROL, &LANDS_YOU_CONTROL)],
        }),
    ])
    .card();
