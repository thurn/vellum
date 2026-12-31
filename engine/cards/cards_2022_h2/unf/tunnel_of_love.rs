// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel of Love
//! Artifact — Attraction
//!
//! Visit — Choose an opponent. They choose a creature they control, then you choose a creature you
//! control. You may exile the chosen creatures. If you do, return them to the battlefield under
//! their owners' control at the beginning of the next end step. Otherwise, the chosen creatures
//! fight each other.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may exile the chosen creatures. If you do, return them [...]. Otherwise, the chosen creatures
/// fight each other."
static EXILE_OR_FIGHT: Effect = first_willing(
    you(),
    &sequence(&[exile(those()), delay_with(1, those())]),
    &fight(those(), those()),
);

pub static CARD: CardDef = Printed::TunnelOfLove
    .abilities(&[
        visit(&Effect::Choice(ChoiceEffect::WithOpponent {
            eligible: Players::EachOpponent,
            then: &sequence(&[
                choose_own_then_own(Players::Chosen, you(), creature()),
                EXILE_OR_FIGHT,
            ]),
        })),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
