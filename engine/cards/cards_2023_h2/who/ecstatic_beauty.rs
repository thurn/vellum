// Generated from the card store by `just card header`: notes go below the end marker.
//! Ecstatic Beauty {2}{R}
//! Sorcery
//!
//! Exile the top three cards of your library. You may play those cards until end of turn. Put four
//! time counters on each of those cards that has suspend.
//! Suspend 4—{R}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each of those cards that has suspend".
const WITH_SUSPEND: Objects = Objects::Matching(&Objects::Those, Filter::HasSuspend);

pub static CARD: CardDef = Printed::EcstaticBeauty
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
            add_counters(WITH_SUSPEND, CounterKind::Time, 4),
        ])),
        Ability::suspend(4, mana("{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
