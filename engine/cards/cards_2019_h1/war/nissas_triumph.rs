// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Triumph {G}{G}
//! Sorcery
//!
//! Search your library for up to two basic Forest cards. If you control a Nissa planeswalker,
//! instead search your library for up to three land cards. Reveal those cards, put them into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NISSA: Objects = permanents(Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Subtype(Subtype::Nissa),
    yours(),
]));

pub static CARD: CardDef = Printed::NissasTriumph
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(Amount::Count(&NISSA), Comparison::AtLeast, Amount::Fixed(1)),
        &Effect::Search {
            player: you(),
            filter: land(),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        },
        &Effect::Search {
            player: you(),
            filter: Filter::All(&[
                land(),
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Subtype(Subtype::Forest),
            ]),
            count: Amount::Fixed(2),
            found: Found::RevealToHand,
        },
    ))])
    .card();
