// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspicious Detonation {4}{R}
//! Sorcery
//!
//! This spell costs {3} less to cast if you've sacrificed an artifact this turn.
//! This spell can't be countered. (This includes by the ward ability.)
//! Suspicious Detonation deals 4 damage to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This spell can't be countered."
static CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::This),
    when: When::Never,
};

pub static CARD: CardDef = Printed::SuspiciousDetonation
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(3),
        ))
        .on_the_stack()
        .only_if(&Condition::SacrificedThisTurn(
            Players::You,
            &Filter::Types(Types::ARTIFACT),
        )),
        Ability::rule_change(&CANT_BE_COUNTERED),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
