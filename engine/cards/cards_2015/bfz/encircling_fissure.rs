// Generated from the card store by `just card header`: notes go below the end marker.
//! Encircling Fissure {2}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn by creatures target opponent controls.
//! Awaken 2—{4}{W} (If you cast this spell for {4}{W}, also put two +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EncirclingFissure
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            prevent_damage(
                Recipients::Permanents(permanents_controlled_by(&target_player(), creature())),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            ),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 2),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{4}{W}"),
        counters: 2,
    }])
    .card();
