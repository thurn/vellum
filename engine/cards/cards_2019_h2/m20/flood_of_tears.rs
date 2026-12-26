// Generated from the card store by `just card header`: notes go below the end marker.
//! Flood of Tears {4}{U}{U}
//! Sorcery
//!
//! Return all nonland permanents to their owners' hands. If you return four or more nontoken
//! permanents you control this way, you may put a permanent card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloodOfTears
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(Filter::Not(&Filter::Types(Types::LAND)))),
        if_then(
            Condition::Compare(
                // The nontoken permanents returned, less those an opponent controlled.
                Amount::Count(&Objects::ExceptThoseOf(
                    &Objects::Matching(&Objects::Those, Filter::Not(&Filter::Token)),
                    &Players::EachOpponent,
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::PERMANENT)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ),
    ]))])
    .card();
