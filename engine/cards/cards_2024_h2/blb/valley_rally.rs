// Generated from the card store by `just card header`: notes go below the end marker.
//! Valley Rally {2}{R}
//! Instant
//!
//! Gift a Food (You may promise an opponent a gift as you cast this spell. If you do, they create a
//! Food token before its other effects. It's an artifact with "{2}, {T}, Sacrifice this token: You
//! gain 3 life.")
//! Creatures you control get +2/+0 until end of turn. If the gift was promised, target creature you
//! control gains first strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, GIFT_A_FOOD};

pub static CARD: CardDef = Printed::ValleyRally
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()).if_paid(CastingKind::Gift))
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_FOOD),
            modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
