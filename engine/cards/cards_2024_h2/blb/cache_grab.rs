// Generated from the card store by `just card header`: notes go below the end marker.
//! Cache Grab {1}{G}
//! Instant
//!
//! Mill four cards. You may put a permanent card from among the cards milled this way into your
//! hand. If you control a Squirrel or returned a Squirrel card to your hand this way, create a Food
//! token. (To mill four cards, put the top four cards of your library into your graveyard. A Food
//! token is an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::CacheGrab
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 4),
        may_choose(
            you(),
            Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(
            Condition::Any(&[
                exists(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Squirrel),
                    yours(),
                ]))),
                Condition::Is(
                    Objects::Matching(&those(), Filter::Subtype(Subtype::Squirrel)),
                    Filter::Any,
                ),
            ]),
            &create_tokens(you(), &FOOD, 1),
        ),
    ]))])
    .card()
    .creating(&[&FOOD]);
