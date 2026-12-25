// Generated from the card store by `just card header`: notes go below the end marker.
//! Grapple with the Past {1}{G}
//! Instant
//!
//! Mill three cards, then you may return a creature or land card from your graveyard to your hand.
//! (To mill three cards, put the top three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread e8ac78e4d363, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrappleWithThePast
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            mill(you(), 3),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::LAND),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ]))])
    .card();
