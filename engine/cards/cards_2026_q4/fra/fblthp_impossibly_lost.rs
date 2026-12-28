// Generated from the card store by `just card header`: notes go below the end marker.
//! Fblthp, Impossibly Lost {1}{U}
//! Legendary Creature — Homunculus, 1/1
//!
//! When one or more of your opponents are dealt combat damage during your turn, draw two cards. If
//! your library has no cards in it, you win the game. Fblthp's owner shuffles him into their
//! library. (If you draw from an empty library this way, you still win the game.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;

const DAMAGED: Trigger = Trigger::player_dealt(Players::EachOpponent, Dealing::Combat).batched();

const LIBRARY_IS_EMPTY: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Library,
        filter: yours(),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::FblthpImpossiblyLost
    .abilities(&[Ability::triggered(&DAMAGED)
        .triggers_while(&Condition::TurnOf(Players::You))
        .effect(&sequence(&[
            draw(you(), 2),
            if_then(LIBRARY_IS_EMPTY, &win_game(you())),
            shuffle_into(owner_of(this()), this()),
        ]))])
    .wordings(&[Wording::of(0).says_owner_shuffles()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::FblthpImpossiblyLost;
    const BEARS: &str = Card::GrizzlyBears;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        // Damage to two opponents in one combat damage step is one event, so two cards are drawn.
        Scenario::setup()
            .titled("two opponents dealt combat damage together make Fblthp trigger once")
            .seats(3)
            .battlefield(P0, &[SELF, BEARS])
            .library(P0, &[ISLAND; 6])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SELF),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                ME.attacks_with(BEARS),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                THEM.life(19),
                Player(P2).life(18),
                ME.has_cards(Zone::Hand, 2),
                ME.controls(SELF, 0),
                ME.has_cards(Zone::Library, 5),
            ]),
        Scenario::setup()
            .titled("Fblthp wins the game when the draw empties the library")
            .battlefield(P0, &[SELF])
            .library(P0, &[ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SELF),
                wins(ME),
            ]),
    ];
}
