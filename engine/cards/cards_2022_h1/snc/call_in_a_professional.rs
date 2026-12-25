// Generated from the card store by `just card header`: notes go below the end marker.
//! Call In a Professional {2}{R}
//! Instant
//!
//! Players can't gain life this turn. Damage can't be prevented this turn. Call In a Professional
//! deals 3 damage to any target. (Shield counters don't prevent this damage as they're removed.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_PREVENTION: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

pub static CARD: CardDef = Printed::CallInAProfessional
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            cant_gain_life(Players::EachPlayer, Duration::EndOfTurn),
            change_rule(&NO_PREVENTION, Duration::EndOfTurn),
            deal_damage_to_any_target(3),
        ]))])
    .card();
