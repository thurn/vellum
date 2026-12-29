// Generated from the card store by `just card header`: notes go below the end marker.
//! Helmut Zemo, Mastermind {2}{U}
//! Legendary Creature — Human Noble Villain, 2/2
//!
//! Whenever Helmut Zemo attacks, you may cast target instant or sorcery card with mana value less
//! than or equal to his power from your graveyard. If that spell would be put into your graveyard,
//! exile it instead. If you cast a spell this way, put a +1/+1 counter on Helmut Zemo.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelmutZemoMastermind
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            may_cast_on(
                you(),
                target(),
                &const { CastTerms::PLAIN.exiled_instead() },
            ),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
