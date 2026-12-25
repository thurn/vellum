// Generated from the card store by `just card header`: notes go below the end marker.
//! Annie Joins Up {1}{R}{G}{W}
//! Legendary Enchantment
//!
//! When Annie Joins Up enters, it deals 5 damage to target creature or planeswalker an opponent
//! controls.
//! If a triggered ability of a legendary creature you control triggers, that ability triggers an
//! additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If a triggered ability of a legendary creature you control triggers, that ability triggers an
/// additional time."
static LEGENDS_TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[
            creature(),
            Filter::Supertypes(Supertypes::LEGENDARY),
            yours(),
        ])),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::AnnieJoinsUp
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
        Ability::rule_change(&LEGENDS_TRIGGER_AGAIN),
    ])
    .card();
