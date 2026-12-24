// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare's Thirst {B}
//! Instant
//!
//! You gain 1 life. Target creature gets -X/-X until end of turn, where X is the amount of life you
//! gained this turn.
// End of the generated card header.
// Provisional (unread a3b1d55872cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmaresThirst
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            gain_life(you(), 1),
            modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
