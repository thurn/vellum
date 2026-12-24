// Generated from the card store by `just card header`: notes go below the end marker.
//! You're Confronted by Robbers {3}{W}
//! Instant
//!
//! Choose one —
//! • Stall for Time — Tap up to three target creatures.
//! • Call for Aid — Create three 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (unread 30d74e2c73d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: You're Confronted by Robbers
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::YoureConfrontedByRobbers
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Tap(target()),
            &[TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        )
        .costed(ManaCost::NONE, Some("Stall for Time")),
        Mode::new(&create_tokens(you(), &SOLDIER, 3), &[])
            .costed(ManaCost::NONE, Some("Call for Aid")),
    ]))])
    .card()
    .creating(&[&SOLDIER]);
