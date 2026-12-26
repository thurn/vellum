// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhonas's Stalwart {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! You may exert this creature as it attacks. When you do, it gets +1/+1 until end of turn and
//! can't be blocked by creatures with power 2 or less this turn. (An exerted creature won't untap
//! during your next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhonassStalwart
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            change_rule(
                &blocked_by(this(), BlockedBy::Matching(&power_at_most(2))),
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop, Join::AndShared])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).joined(&[Join::AndShared]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
