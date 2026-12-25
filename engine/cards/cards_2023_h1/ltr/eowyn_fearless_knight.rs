// Generated from the card store by `just card header`: notes go below the end marker.
//! Éowyn, Fearless Knight {2}{R}{W}
//! Legendary Creature — Human Knight, 3/4
//!
//! Haste
//! When Éowyn enters, exile target creature an opponent controls with greater power. Legendary
//! creatures you control gain protection from each of that creature's colors until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDS: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Supertypes(Supertypes::LEGENDARY),
    yours(),
]));

const EXILED: Objects = target();

/// "Exile target creature an opponent controls with greater power. Legendary creatures you
/// control gain protection from each of that creature's colors until end of turn."
static EXILE_AND_PROTECT: Effect = sequence(&[
    exile(EXILED),
    modify(
        LEGENDS,
        &[Modification::AddProtection(Protection::ColorsOf(&EXILED))],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::EowynFearlessKnight
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&EXILE_AND_PROTECT).target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
            Filter::stat(Stat::Power, Comparison::MoreThan, StatValue::SourcePower),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
