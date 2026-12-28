// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenant Patriarch {4}{B}
//! Creature — Spirit, 4/3
//!
//! When this creature enters, if {W} was spent to cast it, target player skips their next combat
//! phase.
//! This creature can't block.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_COMBAT: KeywordEffect =
    KeywordEffect::NextTime(NextTime::SkipPhase(target_player(), TurnPhase::Combat));

pub static CARD: CardDef = Printed::RevenantPatriarch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{W}")))
            .target(&TargetSpec::player())
            .effect(&Effect::Keyword(&SKIP_COMBAT)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();
