// Generated from the card store by `just card header`: notes go below the end marker.
//! Tannuk, Memorial Ensign {1}{R}{G}
//! Legendary Creature — Kavu Pilot, 2/4
//!
//! Landfall — Whenever a land you control enters, Tannuk deals 1 damage to each opponent. If this
//! is the second time this ability has resolved this turn, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TannukMemorialEnsign
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .effect(&sequence(&[
        deal_damage_to(each_opponent(), 1),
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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
