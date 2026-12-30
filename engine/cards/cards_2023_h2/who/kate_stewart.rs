// Generated from the card store by `just card header`: notes go below the end marker.
//! Kate Stewart {1}{U}{R}{W}
//! Legendary Creature — Human Scientist, 3/3
//!
//! Whenever you put one or more time counters on a permanent you control, create a 1/1 white
//! Soldier creature token.
//! Whenever Kate Stewart attacks, you may pay {8}. If you do, attacking creatures get +X/+X until
//! end of turn, where X is the number of time counters among permanents you control.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Kate Stewart
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::KateStewart
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::Time),
                    vellum_card::Subject::A(Filter::Whose(&Players::You)),
                )
                .batched()
                .whose(Players::You)
            },
        )
        .effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{8}")),
                if_then(
                    if_you_do(),
                    &modify(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Attacking,
                        ])),
                        &[Modification::plus_pt_by(
                            &Amount::Counters(
                                permanents_controlled_by(&Players::You, Filter::Any),
                                CounterKind::Time,
                            ),
                            &Amount::Counters(
                                permanents_controlled_by(&Players::You, Filter::Any),
                                CounterKind::Time,
                            ),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).says_among()])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
