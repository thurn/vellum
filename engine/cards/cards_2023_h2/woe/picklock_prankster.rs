// Generated from the card store by `just card header`: notes go below the end marker.
//! Picklock Prankster {1}{U}
//! Creature — Faerie Rogue, 1/3
//!
//! Flying, vigilance
//!
//! Free the Fae {1}{U}
//! Instant — Adventure
//!
//! Mill four cards. Then put an instant, sorcery, or Faerie card from among the milled cards into
//! your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PicklockPrankster,
    PrintedShape::PicklockPrankster,
    &[
        Printed::PicklockPrankster.keywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        Printed::FreeTheFae.abilities(&[Ability::spell().effect(&sequence(&[
            mill(you(), 4),
            choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::AnyOf(&[
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                        Filter::Subtype(Subtype::Faerie),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]))]),
    ],
);
