// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Yojimbo {3}{W}
//! Enchantment Creature — Saga Samurai, 5/5
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Exile target artifact, enchantment, or tapped creature an opponent controls.
//! II, III — Until your next turn, creatures can't attack you unless their controller pays {2} for
//! each of those creatures.
//! IV — Create X Treasure tokens, where X is the number of opponents who control a creature with
//! power 4 or greater.
//! Vigilance
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;

const OPPONENTS_WITH_POWER_4: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &exists(&permanents(Filter::All(&[
        creature_you_control(),
        Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(4)),
    ]))),
);

pub static CARD: CardDef = Printed::SummonYojimbo
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile(target())),
        Ability::chapters::<2, 3>().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::AttackCost(ManaCost::generic(2)),
                when: When::AsUsual,
            },
            Duration::UntilYourNextTurn,
        )),
        Ability::chapter(4)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &TREASURE,
                OPPONENTS_WITH_POWER_4,
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
