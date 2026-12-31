// Generated from the card store by `just card header`: notes go below the end marker.
//! Wellspring {1}{G}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, gain control of enchanted land until end of turn.
//! At the beginning of your upkeep, untap enchanted land. You gain control of that land until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Objects;

const TAKE_THE_LAND: Effect = modify(
    Objects::AttachedTo,
    &[Modification::Control],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::Wellspring
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&TAKE_THE_LAND),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::Untap(Objects::AttachedTo),
            TAKE_THE_LAND,
        ])),
    ])
    .wordings(&[Wording::of(2)
        .says_you_at(&[1])
        .refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
