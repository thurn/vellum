// Generated from the card store by `just card header`: notes go below the end marker.
//! Practiced Offense {2}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature target player controls. Target creature gains your choice
//! of double strike or lifelink until end of turn.
//! Flashback {1}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PracticedOffense
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::player(), TargetSpec::creature()])
        .effect(&sequence(&[
            add_counters(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                CounterKind::PlusOne,
                1,
            ),
            modify_by_choice(
                nth_target(1),
                &[
                    Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
