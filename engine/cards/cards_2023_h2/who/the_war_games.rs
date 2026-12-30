// Generated from the card store by `just card header`: notes go below the end marker.
//! The War Games {2}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Each player creates three tapped 1/1 white Warrior creature tokens. The tokens are goaded
//! for as long as this Saga remains on the battlefield.
//! II, III — Put a +1/+1 counter on each Warrior creature.
//! IV — You may exile a nontoken creature you control. When you do, exile all Warriors.
// End of the generated card header.

use crate::prelude::*;

static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::TheWarGames
    .abilities(&[
        Ability::chapters::<1, 1>().effect(&sequence(&[
            create_tapped_tokens(each_player(), &WARRIOR, 3),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::GoadedMatching(those()),
                    when: When::AsUsual,
                },
                duration: Duration::WhileSource(SourceBound::REMAINS),
            },
        ])),
        Ability::chapters::<2, 3>().effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Warrior),
            ])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::chapters::<4, 4>().effect(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    creature_you_control(),
                    Filter::Not(&Filter::Token),
                ])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            reflexive(if_you_do(), 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .effect(&exile(permanents(Filter::Subtype(Subtype::Warrior)))),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
