// Generated from the card store by `just card header`: notes go below the end marker.
//! Silundi Vision {2}{U}
//! Instant
//!
//! Look at the top six cards of your library. You may reveal an instant or sorcery card from among
//! them and put it into your hand. Put the rest on the bottom of your library in a random order.
//!
//! Silundi Isle
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread cd796d802fb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SilundiVision,
    PrintedShape::SilundiVision,
    &[
        Printed::SilundiVision.abilities(&[Ability::spell().effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
            ]))),
            LibraryOrder::Random,
        ))]),
        Printed::SilundiIsle.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
    ],
);
