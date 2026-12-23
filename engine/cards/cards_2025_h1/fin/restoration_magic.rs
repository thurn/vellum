// Generated from the card store by `just card header`: notes go below the end marker.
//! Restoration Magic {W}
//! Instant
//!
//! Tiered (Choose one additional cost.)
//! • Cure — {0} — Target permanent gains hexproof and indestructible until end of turn.
//! • Cura — {1} — Target permanent gains hexproof and indestructible until end of turn. You gain 3
//! life.
//! • Curaga — {3}{W} — Permanents you control gain hexproof and indestructible until end of turn.
//! You gain 6 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHIELD: &[Modification] = &[Modification::AddKeywords(
    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
)];
const ANY_PERMANENT: &[TargetSpec] = &[TargetSpec::permanent(Filter::Types(Types::PERMANENT))];

pub static CARD: CardDef = Printed::RestorationMagic
    .abilities(&[Ability::modal(&Modal::tiered(&[
        Mode::new(
            &modify(target(), SHIELD, Duration::EndOfTurn),
            ANY_PERMANENT,
        )
        .costed(ManaCost::NONE, Some("Cure")),
        Mode::new(
            &sequence(&[
                modify(target(), SHIELD, Duration::EndOfTurn),
                gain_life(you(), 3),
            ]),
            ANY_PERMANENT,
        )
        .costed(mana("{1}"), Some("Cura")),
        Mode::new(
            &sequence(&[
                modify(permanents(yours()), SHIELD, Duration::EndOfTurn),
                gain_life(you(), 6),
            ]),
            &[],
        )
        .costed(mana("{3}{W}"), Some("Curaga")),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
