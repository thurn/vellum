// Generated from the card store by `just card header`: notes go below the end marker.
//! Crosis's Catacombs
//! Land — Lair
//!
//! When this land enters, sacrifice it unless you return a non-Lair land you control to its owner's
//! hand.
//! {T}: Add {U}, {B}, or {R}.
// End of the generated card header.
// Provisional (unread e630477aeb9a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrosissCatacombs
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
            colors: 0b00_1110,
            amount: 1,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
