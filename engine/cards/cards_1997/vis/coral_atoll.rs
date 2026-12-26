// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Atoll
//! Land
//!
//! This land enters tapped.
//! When this land enters, sacrifice it unless you return an untapped Island you control to its
//! owner's hand.
//! {T}: Add {C}{U}.
// End of the generated card header.
// Provisional (unread 18d0f5aed880, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralAtoll
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::Not(&Filter::Tapped),
                ])),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::mana_of(
            Cost::TAP,
            &[
                Term::of(ManaColor::Colorless, 1),
                Term::one(ManaColor::Blue),
            ],
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
