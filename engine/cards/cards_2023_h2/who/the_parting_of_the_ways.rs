// Generated from the card store by `just card header`: notes go below the end marker.
//! The Parting of the Ways {4}{R}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile the top five cards of your library. For each nonland card exiled this way, put a
//! number of time counters on that card equal to its mana value. If it doesn't have suspend, it
//! gains suspend.
//! II — Time travel, then time travel.
//! III — For each opponent, destroy up to one target artifact that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put a number of time counters on that card equal to its mana value. If it doesn't have
/// suspend, it gains suspend."
static SUSPEND_FOR_MANA_VALUE: Effect = sequence(&[
    Effect::AddCounters {
        objects: Objects::Each,
        kind: CounterKind::Time,
        count: Amount::ManaValue(Objects::Each),
    },
    Effect::Keyword(&KeywordEffect::GainSuspend(Objects::Each)),
]);

pub static CARD: CardDef = Printed::ThePartingOfTheWays
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            exile(top_of_library(&you(), 5)),
            for_each_object(matching(&those(), nonland()), &SUSPEND_FOR_MANA_VALUE),
        ])),
        Ability::chapter(2).effect(&sequence(&[time_travel(), time_travel()])),
        Ability::chapter(3)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .for_each_opponent(),
            )
            .effect(&destroy(target())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
