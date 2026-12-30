// Generated from the card store by `just card header`: notes go below the end marker.
//! Sudden Demise {X}{R}
//! Sorcery
//!
//! Choose a color. Sudden Demise deals X damage to each creature of the chosen color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuddenDemise
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Color),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Chosen(ChosenKind::Color),
            ]))),
            amount: Amount::X,
        },
    ]))])
    .card();
