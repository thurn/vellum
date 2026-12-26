// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Rage {2}{R}
//! Instant
//!
//! Kicker {8}{R} (You may pay an additional {8}{R} as you cast this spell.)
//! This spell can't be countered.
//! Urza's Rage deals 3 damage to any target. If this spell was kicked, instead it deals 10 damage
//! to that permanent or player and the damage can't be prevented.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasRage
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&if_else(
                Condition::Paid(CastingKind::Kicker),
                &deal_unpreventable_damage_to_any_target(10),
                &deal_damage_to_any_target(3),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::That(ReferenceNoun::Permanent)),
    ])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{8}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
