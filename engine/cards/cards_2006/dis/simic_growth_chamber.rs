// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Growth Chamber
//! Land
//!
//! This land enters tapped.
//! When this land enters, return a land you control to its owner's hand.
//! {T}: Add {G}{U}.
// End of the generated card header.
// Provisional (unread 883e1108073f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicGrowthChamber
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
            &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
