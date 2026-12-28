// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Archaeologist {1}{R}
//! Creature — Goblin Artificer, 1/2
//!
//! {R}, {T}: Flip a coin. If you win the flip, destroy target artifact and untap this creature. If
//! you lose the flip, sacrifice this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinArchaeologist
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &sequence(&[destroy(target()), Effect::Untap(this())]),
                    &sacrifice(this()),
                ),
            ]))],
    )
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And, Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
