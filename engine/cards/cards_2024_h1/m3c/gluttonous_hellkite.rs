// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Hellkite {X}{X}{B}{R}{G}
//! Creature — Dragon, 3/3
//!
//! When you cast this spell, each player sacrifices X creatures. This creature enters with two
//! +1/+1 counters on it for each creature sacrificed this way.
//! Flying, trample
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player sacrifices X creatures", then the spell keeps how many that was.
static SACRIFICES: Effect = sequence(&[
    Effect::SacrificeChosen {
        player: each_player(),
        filter: creature(),
        count: Amount::X,
        distinct_types: Types::NONE,
        other: false,
    },
    Effect::Keyword(&KeywordEffect::RememberSacrificedOnSpell),
]);

pub static CARD: CardDef = Printed::GluttonousHellkite
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&SACRIFICES),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Times(2, &Amount::Paid(PaidAmount::SacrificedForSpell)),
        ))
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
