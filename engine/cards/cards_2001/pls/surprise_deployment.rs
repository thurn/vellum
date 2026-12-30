// Generated from the card store by `just card header`: notes go below the end marker.
//! Surprise Deployment {3}{W}
//! Instant
//!
//! Cast this spell only during combat.
//! You may put a nonwhite creature card from your hand onto the battlefield. At the beginning of
//! the next end step, return that creature to your hand. (Return it only if it's on the
//! battlefield.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurpriseDeployment
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[creature(), Filter::Not(&Filter::Colors(Colors::WHITE))]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
