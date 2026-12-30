// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusion of Choice {U}
//! Instant
//!
//! You choose how each player votes this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionOfChoice
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChangeRule {
            rule: &RuleChange {
                players: Players::You,
                what: Governed::ChooseVotes,
                when: When::AsUsual,
            },
            duration: Duration::EndOfTurn,
        },
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ILLUSION: &str = Card::IllusionOfChoice;
    const TEMPEST: &str = Card::FatefulTempest;
    const PAST: u8 = 0;
    const PRESENT: u8 = 1;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Its caster chooses every vote this turn and draws a card")
                .interaction(&[TEMPEST])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[ILLUSION, TEMPEST])
                .library(
                    P0,
                    &[Card::Island, Prop::Vanilla, Card::Mountain, Card::Island],
                )
                .actions(&[
                    ME.casts(ILLUSION),
                    Resolve,
                    ME.has(Zone::Hand, Card::Island, 1),
                    ME.casts(TEMPEST),
                    Resolve,
                    ME.chooses_number(PAST),
                    ME.chooses_number(PRESENT),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Exile, Card::Mountain, 1),
                    THEM.life(18),
                ]),
        ];
}
