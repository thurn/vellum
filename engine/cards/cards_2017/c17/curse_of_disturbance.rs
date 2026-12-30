// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Disturbance {2}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player is attacked, create a 2/2 black Zombie creature token. Each opponent
//! attacking that player does the same.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::OPPONENTS_ATTACKING_THAT_PLAYER;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::CurseOfDisturbance
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&sequence(&[
            create_tokens(you(), &ZOMBIE, 1),
            create_tokens(OPPONENTS_ATTACKING_THAT_PLAYER, &ZOMBIE, 1),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const CURSE: &str = Card::CurseOfDisturbance;
    const ZOMBIE: &str = "Zombie Token";

    const POD: Scenario = Scenario::setup()
        .seats(3)
        .hand(P0, &[CURSE])
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .battlefield(P2, &[Prop::Vanilla, Prop::Flier])
        .library(P0, &[Card::Swamp; 2])
        .library(P1, &[Card::Swamp; 2])
        .library(P2, &[Card::Swamp; 2]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("You and the attacking opponent make one Zombie each for two attackers")
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(Player(P1)),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                attacks(Player(P2), Player(P1)),
                Player(P2).attacks_with(Prop::Flier),
                attacks(Player(P2), Player(P1)),
                Resolve,
                stack(0),
                ME.controls(ZOMBIE, 1),
                Player(P1).controls(ZOMBIE, 0),
                Player(P2).controls(ZOMBIE, 1),
            ]),
        // "If no creatures are attacking the enchanted player as a Curse's ability resolves (most
        // likely because they've left the battlefield), only the Curse's controller performs its
        // actions."
        POD.titled("Only you make a Zombie once the attacker has left the battlefield")
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(Player(P1)),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P1).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                attacks(Player(P2), Player(P1)),
                Player(P2).done_attacking(),
                Player(P1).casts(Prop::Removal),
                Player(P1).targets(Prop::Vanilla),
                // The spell resolves first, and then the trigger.
                Resolve,
                stack(0),
                ME.controls(ZOMBIE, 1),
                Player(P2).controls(ZOMBIE, 0),
            ]),
        POD.titled("An attack on only the enchanted player's planeswalker makes no Zombie")
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(Player(P1)),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                Player(P2).chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                Player(P2).done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                ME.controls(ZOMBIE, 0),
                Player(P2).controls(ZOMBIE, 0),
            ]),
        POD.titled("Enchanting yourself makes Zombies for both as an opponent attacks you")
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                attacks(Player(P2), Player(P0)),
                Player(P2).done_attacking(),
                Resolve,
                ME.controls(ZOMBIE, 1),
                Player(P1).controls(ZOMBIE, 0),
                Player(P2).controls(ZOMBIE, 1),
            ]),
    ];
}
