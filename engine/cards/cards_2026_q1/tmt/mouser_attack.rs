// Generated from the card store by `just card header`: notes go below the end marker.
//! Mouser Attack! {1}{R}
//! Instant
//!
//! Choose one —
//! • Create a 1/1 colorless Robot artifact creature token.
//! • Target creature gets +3/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 9bf5dea3ad88, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mouser Attack!
static ROBOT: CardDef = Token::RobotToken.card();

pub static CARD: CardDef = Printed::MouserAttack
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &ROBOT, 1), &[]),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card()
    .creating(&[&ROBOT]);
