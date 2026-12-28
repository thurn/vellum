// Generated from the card store by `just card header`: notes go below the end marker.
//! Georgiou, Terran Emperor {4}{B}{B}
//! Legendary Creature — Human Rogue Noble, 4/6
//!
//! You don't lose the game for having 0 or less life.
//! At the beginning of your end step, you lose 3 life and draw a card. Then if your life total is 0
//! or less, create ten 1/1 red Officer creature tokens.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Georgiou, Terran Emperor
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::GeorgiouTerranEmperor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::DONT_LOSE_AT_ZERO_LIFE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            lose_life(you(), 3),
            draw(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtMost,
                    Amount::Fixed(0),
                ),
                &create_tokens(you(), &OFFICER, 10),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .says_you_at(&[0])
        .joined(&[Join::And, Join::StopThen])])
    .card()
    .creating(&[&OFFICER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GEORGIOU: &str = Card::GeorgiouTerranEmperor;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("falling to 0 life makes ten Officers and loses nothing")
                .battlefield(P0, &[GEORGIOU])
                .life(P0, 3)
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.life(0),
                    ME.controls("Officer Token", 10),
                ]),
        ];
}
