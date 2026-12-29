// Generated from the card store by `just card header`: notes go below the end marker.
//! Redress Fate {6}{W}{W}
//! Sorcery
//!
//! Return all artifact and enchantment cards from your graveyard to the battlefield.
//! Miracle {3}{W} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedressFate
    .abilities(&[
        Ability::spell().effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))),
        Ability::miracle(),
    ])
    .casting(&[CastingOption::Miracle(mana("{3}{W}"))])
    .card();
