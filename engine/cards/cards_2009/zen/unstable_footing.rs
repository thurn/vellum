// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Footing {R}
//! Instant
//!
//! Kicker {3}{R} (You may pay an additional {3}{R} as you cast this spell.)
//! Damage can't be prevented this turn. If this spell was kicked, it deals 5 damage to target
//! player or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static NO_PREVENTION: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

pub static CARD: CardDef = Printed::UnstableFooting
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            )
            .if_paid(CastingKind::Kicker),
        )
        .effect(&sequence(&[
            change_rule(&NO_PREVENTION, Duration::EndOfTurn),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &deal_damage_to_any_target(5),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
