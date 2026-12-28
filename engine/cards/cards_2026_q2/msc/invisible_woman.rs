// Generated from the card store by `just card header`: notes go below the end marker.
//! Invisible Woman {2}{W}
//! Legendary Creature — Human Hero, 3/3
//!
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a
//! 0/3 colorless Wall creature token with defender and reach.
//! Whenever you attack, you may pay {R}{G}{W}{U}. When you do, target creature gets +1/+0 until end
//! of turn for each creature you control and can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invisible Woman
static WALL: CardDef = Token::WallTokenC03
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .card();

pub static CARD: CardDef = Printed::InvisibleWoman
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&create_tokens(you(), &WALL, 1)),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{R}{G}{W}{U}")),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                        &Amount::Fixed(0),
                    )],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card()
    .creating(&[&WALL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
