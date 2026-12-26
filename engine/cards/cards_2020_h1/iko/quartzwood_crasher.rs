// Generated from the card store by `just card header`: notes go below the end marker.
//! Quartzwood Crasher {2}{R}{R}{G}
//! Creature — Dinosaur Beast, 6/6
//!
//! Trample
//! Whenever one or more creatures you control with trample deal combat damage to a player, create
//! an X/X green Dinosaur Beast creature token with trample, where X is the amount of damage those
//! creatures dealt to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static TRAMPLERS: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[creature(), yours(), Filter::Keywords(Keywords::TRAMPLE)]),
    Players::EachPlayer,
);

static DINOSAUR_BEAST: CardDef = unprinted_token(
    "Dinosaur Beast Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Dinosaur, Subtype::Beast]),
    Colors::GREEN,
    Some((0, 0)),
)
.keywords(Keywords::TRAMPLE)
.abilities(&[Ability::sized_by_x()])
.card();

static SIZED_DINOSAUR_BEAST: SizedTokens = SizedTokens {
    player: you(),
    token: &DINOSAUR_BEAST,
    count: Amount::Fixed(1),
    size: Amount::Carried,
};

pub static CARD: CardDef = Printed::QuartzwoodCrasher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&TRAMPLERS).effect(&Effect::CreateSizedTokens(&SIZED_DINOSAUR_BEAST))
    ])
    .card()
    .creating(&[&DINOSAUR_BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRASHER: &str = Card::QuartzwoodCrasher;
    const BEAST: &str = "Dinosaur Beast Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Only combat damage dealt by creatures with trample counts toward the Dinosaur Beast token",
        )
        .battlefield(P0, &[CRASHER, Card::GrizzlyBears])
        .library(P0, &[Card::Forest])
        .library(P1, &[Card::Forest])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRASHER),
            ME.attacks_with(Card::GrizzlyBears),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(12),
            ME.controls(BEAST, 1),
            ME.token_pt(BEAST, 6, 6),
        ]),
        Scenario::new(
            "Blocked Quartzwood Crasher creates a token sized to the trample damage dealt to the player",
        )
        .battlefield(P0, &[CRASHER])
        .battlefield(P1, &[Card::GrizzlyBears])
        .library(P0, &[Card::Forest])
        .library(P1, &[Card::Forest])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRASHER),
            THEM.chooses(DecisionKind::Blocker, Card::GrizzlyBears),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.controls(BEAST, 1),
            ME.token_pt(BEAST, 4, 4),
        ]),
    ];
}
