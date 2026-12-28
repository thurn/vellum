// Generated from the card store by `just card header`: notes go below the end marker.
//! Alien Invasion {1}{R}{R}{G}
//! Enchantment
//!
//! At the beginning of combat on your turn, create a 1/1 red Alien creature token with haste and
//! "This token attacks each combat if able." Put a +1/+1 counter on it for each invasion counter on
//! this enchantment, then put an invasion counter on this enchantment.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alien Invasion
static ALIEN: CardDef = Token::AlienToken
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::AlienInvasion
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &ALIEN, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Counters(Objects::This, CounterKind::Invasion),
                },
                add_counters(this(), CounterKind::Invasion, 1),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::Name),
    ])])
    .card()
    .creating(&[&ALIEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
