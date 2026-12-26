// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigarda's Splendor {2}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, note your life total.
//! At the beginning of your upkeep, draw a card if your life total is greater than or equal to the
//! last noted life total for this enchantment. Then note your life total.
//! Whenever you cast a white spell, you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardasSplendor
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::NoteLifeTotal)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            if_then(
                Condition::Compare(
                    Amount::Life(you()),
                    Comparison::AtLeast,
                    Amount::NotedLifeTotal(this()),
                ),
                &draw(you(), 1),
            ),
            Effect::NoteLifeTotal(you()),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .effect(&gain_life(you(), 1)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPLENDOR: &str = Card::SigardasSplendor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The upkeep still compares the last note after the enchantment leaves")
            .interaction(&[Card::LightningBolt, Card::Naturalize])
            .life(P0, 200)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P0, &[SPLENDOR, Card::LightningBolt])
            .hand(P1, &[Card::Naturalize])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(SPLENDOR),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                ME.passes(),
                THEM.casts(Card::Naturalize),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, SPLENDOR, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("A missed draw notes the lower total for the next upkeep")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SPLENDOR, Card::LightningBolt])
            .library(P0, &[Card::Island; 5])
            .library(P1, &[Card::Forest; 5])
            .actions(&[
                ME.casts(SPLENDOR),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets_player(ME),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 1),
                advance_to(5, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 3),
            ]),
    ];
}
