// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of New Benalia {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! Whenever this creature enlists a creature, scry 2.
//! Discard a card: This creature gains indestructible until end of turn. Tap it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfNewBenalia
    .abilities(&[
        Ability::enlist(),
        Ability::triggered(&Trigger::enlists(vellum_card::Subject::This)).effect(&scry(you(), 2)),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
