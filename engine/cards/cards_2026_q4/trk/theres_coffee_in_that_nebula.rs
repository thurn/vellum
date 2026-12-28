// Generated from the card store by `just card header`: notes go below the end marker.
//! There's Coffee in that Nebula {1}{W}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a Plains card or nonland permanent
//! card with mana value 3 or less from among them and put it into your hand. Put the rest on the
//! bottom in a random order.
//! Beam me up {2}{W} (You may cast this card from your graveyard for {2}{W} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheresCoffeeInThatNebula
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        5,
        &Choose {
            count: 1,
            up_to: true,
            filter: Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Not(&Filter::Types(Types::LAND)),
                    mana_value_at_most(3),
                ]),
            ]),
            to: PutTo::Hand { reveal: true },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .casting(&[CastingOption::beam_me_up(mana("{2}{W}"))])
    .card();
