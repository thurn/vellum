// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Churn {1}{B}
//! Instant
//!
//! Mill three cards, then you may return a creature card from your graveyard to your hand. (To mill
//! three cards, put the top three cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread 90f1c5291780, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseChurn
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            mill(you(), 3),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ]))])
    .card();
