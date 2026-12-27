// Generated from the card store by `just card header`: notes go below the end marker.
//! Rattleclaw Mystic {1}{G}
//! Creature — Human Shaman, 2/1
//!
//! {T}: Add {G}, {U}, or {R}.
//! Morph {2} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
//! When this creature is turned face up, add {G}{U}{R}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RattleclawMystic
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1010,
            amount: 1,
        }),
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
            add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1)),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}")))])
    .card();
