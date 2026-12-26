// Generated from the card store by `just card header`: notes go below the end marker.
//! Summary Judgment {1}{W}
//! Instant
//!
//! Summary Judgment deals 3 damage to target tapped creature.
//! Addendum — If you cast this spell during your main phase, it deals 5 damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::SummaryJudgment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Tapped,
        ])))
        .effect(&if_else(
            ADDENDUM,
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(0, "Addendum")])
    .card();
