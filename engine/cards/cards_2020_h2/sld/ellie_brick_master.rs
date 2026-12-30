// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellie, Brick Master {1}{R}
//! Legendary Creature — Human Survivor, 2/1
//!
//! Distract the Horde — Whenever a player attacks one of your opponents, that attacking player
//! creates a tapped 1/1 black Fungus Zombie creature token named Cordyceps Infected that's
//! attacking that opponent.
//! Partner—Survivors (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Attacking;

static INFECTED: CardDef = Token::CordycepsInfected.card();

pub static CARD: CardDef = Printed::EllieBrickMaster
    .abilities(&[
        Ability::triggered(&const { Trigger::attack_group_at_opponent(Filter::Any) }).effect(
            &create_tokens_arriving(
                ATTACKING_PLAYER,
                &INFECTED,
                Amount::Fixed(1),
                Arrival {
                    tapped: true,
                    attacking: Some(Attacking::ThatPlayer),
                    ..Arrival::NONE
                },
            ),
        ),
        Ability::commander_keyword(CommanderKeyword::PartnerVariant("Survivors")),
    ])
    .flavor_words(&[FlavorWord::new(0, "Distract the Horde")])
    .card()
    .creating(&[&INFECTED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELLIE: &str = Card::EllieBrickMaster;
    const PLAIN: &str = Prop::Vanilla;
    const INFECTED: &str = Token::CordycepsInfected.name;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The token is the attacking opponent's, and attacks Ellie's other opponent.
        Scenario::new("an opponent attacking another gets an attacking Infected")
            .seats(3)
            .battlefield(P0, &[ELLIE])
            .battlefield(P1, &[PLAIN])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(PLAIN),
                at(THEM, Player(P2)),
                Resolve,
                THEM.controls(INFECTED, 1),
                THEM.tapped(INFECTED, 1),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P2).life(17),
                ME.life(20),
            ]),
    ];
}
