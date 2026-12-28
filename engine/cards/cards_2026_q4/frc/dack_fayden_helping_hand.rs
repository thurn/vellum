// Generated from the card store by `just card header`: notes go below the end marker.
//! Dack Fayden, Helping Hand {4}{W}{W}
//! Legendary Creature — Human Advisor, 4/6
//!
//! When Dack Fayden enters, reveal cards from the top of your library until you reveal X creature
//! cards, where X is the number of opponents you have. Put those creature cards onto the
//! battlefield, then shuffle. They're goaded for the rest of the game. For each of those
//! permanents, choose a different opponent. Each opponent gains control of the permanent for which
//! they were chosen.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DackFaydenHelpingHand
    .abilities(&[when_enters(&sequence(&[
        Effect::RevealUntilCounted {
            player: you(),
            filter: creature(),
            count: Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            then: &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
        },
        goad_those_for_the_game(),
        distribute_control_to_opponents(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each of two opponents gets a creature that never attacks you")
                .seats(3)
                .hand(P0, &[Card::DackFaydenHelpingHand])
                .battlefield(P0, &[Card::Plains; 6])
                .library(
                    P0,
                    &[
                        Card::Island,
                        Prop::Vanilla,
                        Card::Island,
                        Prop::GreenCreature,
                        Card::Island,
                    ],
                )
                .library(P1, &[Card::Island, Card::Island, Card::Island])
                .library(P2, &[Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::DackFaydenHelpingHand),
                    Resolve,
                    Resolve,
                    // The last opponent is not asked about.
                    ME.chooses_player(Player(P2)),
                    ME.has_cards(Zone::Library, 3),
                    Player(P2).controls(Prop::Vanilla, 1),
                    THEM.controls(Prop::GreenCreature, 1),
                    // A goaded creature attacks, and attacks somebody other than you.
                    advance_to(2, TurnStep::DeclareAttackers),
                    THEM.attacking(Prop::GreenCreature, 1),
                    THEM.passes(),
                    Player(P2).answers(DecisionKind::Blocker, Pick::Done),
                    advance_to(2, TurnStep::PostcombatMain),
                    Player(P2).life(18),
                    // It is still goaded after your next turn has begun.
                    advance_to(4, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(5, TurnStep::PostcombatMain),
                    ME.life(20),
                    Player(P2).life(16),
                ]),
        ];
}
