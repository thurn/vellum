// Generated from the card store by `just card header`: notes go below the end marker.
//! Triskelavus {7}
//! Artifact Creature — Construct, 1/1
//!
//! Flying
//! This creature enters with three +1/+1 counters on it.
//! {1}, Remove a +1/+1 counter from this creature: Create a 1/1 colorless Triskelavite artifact
//! creature token with flying. It has "Sacrifice this token: This token deals 1 damage to any
//! target."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRISKELAVITE: CardDef = Token::TriskelaviteToken
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();

pub static CARD: CardDef = Printed::Triskelavus
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&create_tokens(you(), &TRISKELAVITE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&TRISKELAVITE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
