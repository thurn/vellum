// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Boilerworks
//! Land
//!
//! This land enters tapped.
//! When this land enters, return a land you control to its owner's hand.
//! {T}: Add {U}{R}.
// End of the generated card header.
// Provisional (unread cbe68677e7c1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetBoilerworks
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::mana_of(
            Cost::TAP,
            &[Term::one(ManaColor::Blue), Term::one(ManaColor::Red)],
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
