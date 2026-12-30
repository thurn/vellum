// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Bounty {1}{G}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever enchanted player is attacked, untap all nonland permanents you control. Each opponent
//! attacking that player untaps all nonland permanents they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::OPPONENTS_ATTACKING_THAT_PLAYER;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::CurseOfBounty
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::enchanted_player_is_attacked()).effect(&sequence(&[
            Effect::Untap(permanents_controlled_by(&Players::You, NONLAND)),
            for_each_player(
                OPPONENTS_ATTACKING_THAT_PLAYER,
                &Effect::Untap(permanents_controlled_by(&Players::ThatPlayer, NONLAND)),
            ),
        ])),
    ])
    .card();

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

    const CURSE: &str = Card::CurseOfBounty;

    /// P0 enchants P1, then P2 attacks on turn 3 with two creatures.
    const POD: Scenario = Scenario::setup()
        .seats(3)
        .hand(P0, &[CURSE])
        .battlefield(P0, &[Card::Forest, Card::Forest])
        .permanents(P0, &[Permanent::new(Prop::Artifact).tapped()])
        .battlefield(P2, &[Prop::Vanilla, Prop::Flier])
        .library(P0, &[Card::Forest; 2])
        .library(P1, &[Card::Forest; 2])
        .library(P2, &[Card::Forest; 2]);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("You and the opponent attacking the enchanted player untap, but no lands")
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(Player(P1)),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.tapped(Prop::Artifact, 1),
                Player(P2).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                attacks(Player(P2), Player(P1)),
                Player(P2).attacks_with(Prop::Flier),
                attacks(Player(P2), Player(P1)),
                // One trigger, though two creatures attack.
                stack(1),
                Player(P2).tapped(Prop::Vanilla, 1),
                Resolve,
                ME.tapped(Prop::Artifact, 0),
                ME.tapped(Card::Forest, 2),
                Player(P2).tapped(Prop::Vanilla, 0),
                Player(P2).tapped(Prop::Flier, 0),
                // They are still attacking.
                advance_to(3, TurnStep::PostcombatMain),
                Player(P1).life(15),
            ]),
        POD.titled("An attack on another player than the enchanted one untaps nothing")
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(Player(P1)),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                Player(P2).passes(),
                Player(P2).attacks_with(Prop::Vanilla),
                attacks(Player(P2), Player(P0)),
                Player(P2).done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                ME.life(18),
                ME.tapped(Prop::Artifact, 1),
                Player(P2).tapped(Prop::Vanilla, 1),
            ]),
    ];
}
