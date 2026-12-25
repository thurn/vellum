// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Spelldancer {1}{U}
//! Creature — Phyrexian Rogue, 2/1
//!
//! This creature can't be blocked.
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! Whenever this creature deals combat damage to a player, you may remove two oil counters from it.
//! If you do, when you next cast an instant or sorcery spell this turn, copy that spell. You may
//! choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercurialSpelldancer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay_cost(you(), Cost::part(&CostPart::remove_n(CounterKind::Oil, 2))),
            if_then(if_you_do(), &delay(3)),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Stop, Join::Stop]).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
