// Generated from the card store by `just card header`: notes go below the end marker.
//! Mist of Stagnation {3}{U}{U}
//! Enchantment
//!
//! Permanents don't untap during their controllers' untap steps.
//! At the beginning of each player's upkeep, that player chooses a permanent for each card in their
//! graveyard, then untaps those permanents.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistOfStagnation
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::All(&[]))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                Effect::ChooseCards {
                    player: Players::ThatPlayer,
                    among: permanents(Filter::Any),
                    count: Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::ThatPlayer,
                        Filter::Any,
                    )),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                Effect::Untap(those()),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "the upkeep player untaps one permanent for each card in their graveyard",
            )
            .permanents(P0, &[Permanent::new(Card::MistOfStagnation)])
            .permanents(
                P1,
                &[
                    Permanent::new(Card::Forest).tapped(),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .graveyard(P1, &[Prop::Instant])
            .library(P1, &[Card::Swamp])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.picks(Card::Forest),
                THEM.controls(Card::Forest, 1),
                THEM.tapped(Card::Island, 1),
                THEM.tapped(Card::Forest, 0),
            ]),
        ];
}
