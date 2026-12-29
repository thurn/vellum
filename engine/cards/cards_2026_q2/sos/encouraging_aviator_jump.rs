// Generated from the card store by `just card header`: notes go below the end marker.
//! Encouraging Aviator {2}{U}
//! Creature — Bird Wizard, 2/3
//!
//! Flying
//! Whenever this creature attacks, it becomes prepared. (While it's prepared, you may cast a copy
//! of its spell. Doing so unprepares it.)
//!
//! Jump {U}
//! Instant
//!
//! Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::EncouragingAviatorJump,
    PrintedShape::EncouragingAviator,
    &[
        Printed::EncouragingAviator
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&PREPARE)])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::Jump.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Encouraging Aviator attacking is prepared")
            .battlefield(P0, &[Card::EncouragingAviatorJump])
            .actions(&[
                ME.attacks_with("Encouraging Aviator"),
                ME.done_attacking(),
                Resolve,
                ME.has(Zone::Exile, "Jump", 1),
            ])];
}
