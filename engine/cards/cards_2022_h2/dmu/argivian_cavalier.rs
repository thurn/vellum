// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Cavalier {2}{W}
//! Creature — Orc Knight, 2/2
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! When this creature enters, create a 1/1 white Soldier creature token.
// End of the generated card header.

use crate::prelude::*;

static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::ArgivianCavalier
    .abilities(&[
        Ability::enlist(),
        when_enters(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAVALIER: &str = Card::ArgivianCavalier;
    const SOLDIER: &str = "Soldier Token";
    const WATCHWOLF: &str = Prop::GreenWhiteCreature;
    const GOBLIN: &str = Card::RagingGoblin;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Argivian Cavalier enlists a 3-power creature and attacks as a 5/2")
            .battlefield(P0, &[CAVALIER, WATCHWOLF])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAVALIER),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                ME.chooses(DecisionKind::ChooseObject, WATCHWOLF),
                ME.tapped(WATCHWOLF, 1),
                stack(1),
                Resolve,
                ME.pt(CAVALIER, 5, 2),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(CAVALIER, 2, 2),
            ]),
        Scenario::new("Argivian Cavalier cannot enlist the Soldier it created this turn")
            .battlefield(P0, &[CAVALIER, Card::Plains, Card::Plains, Card::Plains])
            .hand(P0, &[CAVALIER])
            .actions(&[
                ME.casts(CAVALIER),
                Resolve,
                Resolve,
                ME.controls(SOLDIER, 1),
                ME.token_pt(SOLDIER, 1, 1),
                ME.colored(Zone::Battlefield, SOLDIER, Colors::WHITE),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAVALIER),
                advance_to(1, TurnStep::EndOfCombat),
                ME.tapped(SOLDIER, 0),
                THEM.life(18),
            ]),
        Scenario::new("Argivian Cavalier cannot enlist itself")
            .battlefield(P0, &[CAVALIER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAVALIER),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
        Scenario::new("Argivian Cavalier enlists a creature with haste that entered this turn")
            .battlefield(P0, &[CAVALIER, Card::Mountain])
            .hand(P0, &[GOBLIN])
            .interaction(&[GOBLIN])
            .actions(&[
                ME.casts(GOBLIN),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CAVALIER),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                ME.chooses(DecisionKind::ChooseObject, GOBLIN),
                ME.tapped(GOBLIN, 1),
                Resolve,
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
            ]),
    ];
}
