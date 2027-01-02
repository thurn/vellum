// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix Command {1}{G}{U}
//! Instant
//!
//! Choose two —
//! • Return target creature or planeswalker to its owner's hand.
//! • Counter target artifact or enchantment spell.
//! • Put two +1/+1 counters on target creature.
//! • Target player shuffles up to three target cards from their graveyard into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuandrixCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))],
            ),
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )],
            ),
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 2),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &shuffle_into(target_player(), nth_target(1)),
                &[
                    TargetSpec::player(),
                    TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
                ],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COMMAND: &str = Card::QuandrixCommand;
    const BEARS: &str = Card::GrizzlyBears;
    const UNSHUFFLED: &[&str] = &[
        Card::Swamp,
        Card::Island,
        Card::Forest,
        Card::Plains,
        Card::HillGiant,
        Card::Counterspell,
        Card::Mountain,
        Card::WetlandSambar,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The fourth mode's "their graveyard" is that of the player it targets, not of the owner
        // of the creature that the first mode targets.
        Scenario::new("the fourth mode takes cards from the graveyard of its own target player")
            .battlefield(P0, &[Card::Island, Card::Forest, Card::Forest])
            .hand(P0, &[COMMAND])
            .graveyard(P0, &[Card::Plains, Card::Forest, Card::Swamp])
            .library(P0, &[Card::Island])
            .battlefield(P1, &[BEARS])
            .graveyard(P1, &[Card::Mountain])
            .library(P1, UNSHUFFLED)
            .actions(&[
                ME.casts(COMMAND),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.targets_player(ME),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 3 }),
                ME.targets(Card::Plains),
                ME.targets(Card::Forest),
                Resolve,
                THEM.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Graveyard, Card::Plains, 0),
                ME.has(Zone::Library, Card::Plains, 1),
                THEM.has(Zone::Graveyard, Card::Mountain, 1),
                // Only the target player shuffles, so the other draws the card that was on top.
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has(Zone::Hand, Card::Swamp, 1),
            ]),
    ];
}
