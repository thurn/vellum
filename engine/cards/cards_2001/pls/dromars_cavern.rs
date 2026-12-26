// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromar's Cavern
//! Land — Lair
//!
//! When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's
//! hand.
//! {T}: Add {W}, {U}, or {B}.
// End of the generated card header.
// Provisional (unread 5a5e9d1a684b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromarsCavern
    .abilities(&[
        when_enters(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                    Filter::Not(&Filter::Subtype(Subtype::Lair)),
                ])),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0111,
            amount: 1,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
