// Generated from the card store by `just card header`: notes go below the end marker.
//! South Pole Voyager {1}{W}
//! Creature — Human Scout Ally, 2/2
//!
//! Whenever this creature or another Ally you control enters, you gain 1 life. If this is the
//! second time this ability has resolved this turn, draw a card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SouthPoleVoyager
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Ally), yours()])),
    ))
    .effect(&sequence(&[
        gain_life(you(), 1),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();
