// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen Marchesa {1}{R}{W}{B}
//! Legendary Creature — Human Assassin, 3/3
//!
//! Deathtouch, haste
//! When Queen Marchesa enters, you become the monarch.
//! At the beginning of your upkeep, if an opponent is the monarch, create a 1/1 black Assassin
//! creature token with deathtouch and haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ASSASSIN: CardDef = Token::AssassinToken
    .keywords(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    .card();

/// "If an opponent is the monarch": there is a monarch, and it isn't you.
static OPPONENT_IS_MONARCH: Condition = Condition::All(&[
    Condition::Not(&Condition::NoMonarch),
    Condition::Not(&Condition::Holds(Players::You, PlayerDesignation::Monarch)),
]);

pub static CARD: CardDef = Printed::QueenMarchesa
    .keywords(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&OPPONENT_IS_MONARCH)
            .effect(&create_tokens(you(), &ASSASSIN, 1)),
    ])
    .card()
    .creating(&[&ASSASSIN, &crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const QUEEN: &str = Card::QueenMarchesa;
    const BEARS: &str = Card::GrizzlyBears;
    const ASSASSIN: &str = "Assassin Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An opponent who takes the crown gives its old holder an Assassin")
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Plains, Card::Swamp, Card::Swamp],
                )
                .battlefield(P1, &[BEARS])
                .library(P0, &[Card::Swamp; 4])
                .library(P1, &[Card::Forest; 4])
                .hand(P0, &[QUEEN])
                .actions(&[
                    ME.casts(QUEEN),
                    Resolve,
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(QUEEN),
                    THEM.answers(DecisionKind::Blocker, Pick::Done),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(BEARS),
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.designation(PlayerDesignation::Monarch, true),
                    ME.controls(ASSASSIN, 0),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.controls(ASSASSIN, 1),
                ]),
        ];
}
