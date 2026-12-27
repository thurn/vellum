// Generated from the card store by `just card header`: notes go below the end marker.
//! Descent into Madness {3}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, put a despair counter on this enchantment, then each player
//! exiles X permanents they control and/or cards from their hand, where X is the number of despair
//! counters on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DescentIntoMadness
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Despair, 1),
            for_each_player(
                each_player(),
                &Effect::ChooseCards {
                    player: that_player(),
                    among: Objects::And(
                        &permanents_controlled_by(&that_player(), Filter::Any),
                        &hand_of(&that_player()),
                    ),
                    count: Amount::Counters(Objects::This, CounterKind::Despair),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose).places(Place::Exile, Place::None),
                },
            ),
            exile(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DESCENT: &str = Card::DescentIntoMadness;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player chooses one of their permanents or hand cards, and both choices are
        // exiled together: here one permanent and one card in hand.
        Scenario::new("each player exiles a permanent or a card from their hand")
            .battlefield(P0, &[DESCENT, Card::Swamp])
            .library(P0, &[Card::Island])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[Card::Mountain])
            .at(2, P1, TurnStep::Upkeep)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.picks(Card::Swamp),
                THEM.picks(Card::Mountain),
                ME.counters(DESCENT, CounterKind::Despair, 1),
                ME.controls(Card::Swamp, 0),
                THEM.controls(Card::Forest, 1),
            ]),
    ];
}
