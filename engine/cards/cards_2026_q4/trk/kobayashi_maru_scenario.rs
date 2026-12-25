// Generated from the card store by `just card header`: notes go below the end marker.
//! Kobayashi Maru Scenario {1}{U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, choose one that hasn't been chosen —
//! • Hail — Return up to one target creature an opponent controls with mana value 3 or less to its
//! owner's hand.
//! • Sensors — Draw two cards.
//! • Transport — Create two 1/1 red Officer creature tokens.
//! • Abandon Ship — You lose the game.
// End of the generated card header.
// Provisional (unread 9a6ed1effc22, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kobayashi Maru Scenario
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::KobayashiMaruScenario
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose(
                ModeCount::ONE_UNCHOSEN,
                &[
                    Mode::new(
                        &return_to_hand(target()),
                        &[TargetSpec::up_to_one(
                            TargetKind::Permanent,
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::EachOpponent),
                                mana_value_at_most(3),
                            ]),
                        )],
                    )
                    .costed(ManaCost::NONE, Some("Hail")),
                    Mode::new(&draw(you(), 2), &[]).costed(ManaCost::NONE, Some("Sensors")),
                    Mode::new(&create_tokens(you(), &OFFICER, 2), &[])
                        .costed(ManaCost::NONE, Some("Transport")),
                    Mode::new(&lose_game(you()), &[]).costed(ManaCost::NONE, Some("Abandon Ship")),
                ],
            ),
        ),
    ])
    .card()
    .creating(&[&OFFICER]);
