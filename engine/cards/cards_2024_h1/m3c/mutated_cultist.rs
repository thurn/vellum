// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutated Cultist {2}{B}
//! Creature — Eldrazi Horror, 1/3
//!
//! Devoid (This card has no color.)
//! When you cast this spell, remove all counters from up to one target permanent or opponent. The
//! next spell you cast this turn costs {1} less to cast for each counter removed this way.
//! Deathtouch
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutatedCultist
    .keywords(Keywords::DEVOID.union(Keywords::DEATHTOUCH))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::up_to_one(
            TargetKind::PermanentOrOpponent,
            Filter::Any,
        ))
        .effect(&sequence(&[
            Effect::Counters(CounterEffect::RemoveAllCountersFrom(Recipients::Both(
                target_player(),
                target(),
            ))),
            Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellReduction(Amount::ThatMany),
            )),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
