// Generated from the card store by `just card header`: notes go below the end marker.
//! Intellectual Offering {4}{U}
//! Instant
//!
//! Choose an opponent. You and that player each draw three cards.
//! Choose an opponent. Untap all nonland permanents you control and all nonland permanents that
//! player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntellectualOffering
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Opponent),
        draw(you(), 3),
        draw(Players::Chosen, 3),
        choose_value(you(), ChosenKind::Opponent),
        Effect::Untap(Objects::And(
            &permanents_controlled_by(&Players::You, Filter::Not(&Filter::Types(Types::LAND))),
            &permanents_controlled_by(&Players::Chosen, Filter::Not(&Filter::Types(Types::LAND))),
        )),
    ]))])
    .card();
