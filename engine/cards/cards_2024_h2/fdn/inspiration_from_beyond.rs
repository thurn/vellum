// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiration from Beyond {2}{U}
//! Sorcery
//!
//! Mill three cards, then return an instant or sorcery card from your graveyard to your hand.
//! Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspirationFromBeyond
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 3),
        sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}{U}"),
        parts: &[],
    }])
    .card();
