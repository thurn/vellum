// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolene, the Plunder Queen {2}{R}{G}
//! Legendary Creature — Human Warrior, 2/2
//!
//! Whenever a player attacks one or more of your opponents, that attacking player creates a
//! Treasure token.
//! If you would create one or more Treasure tokens, instead create those tokens plus an additional
//! Treasure token.
//! Sacrifice five Treasures: Put five +1/+1 counters on Jolene.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::JoleneThePlunderQueen
    .abilities(&[
        Ability::triggered(&Trigger::your_opponents_are_attacked()).effect(&create_tokens(
            ATTACKING_PLAYER,
            &TREASURE,
            1,
        )),
        Ability::replacing(&Replacement::plus_token_to_subtype(
            Players::You,
            Subtype::Treasure,
            &TREASURE,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Treasure),
            5,
        )]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 5)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOLENE: &str = Card::JoleneThePlunderQueen;
    const TREASURE_TOKEN: &str = "Treasure Token";

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("one attack on two opponents makes one Treasure, and Jolene adds one")
            .seats(3)
            .battlefield(P0, &[JOLENE, Prop::Vanilla, Prop::Shielded])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                attacks(ME, THEM),
                ME.attacks_with(Prop::Shielded),
                attacks(ME, Player(P2)),
                ME.done_attacking(),
                stack(1),
                Resolve,
                ME.controls(TREASURE_TOKEN, 2),
            ]),
        Scenario::new("an opponent who attacks another opponent gets one Treasure")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[JOLENE])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                attacks(THEM, Player(P2)),
                stack(1),
                Resolve,
                THEM.controls(TREASURE_TOKEN, 1),
                ME.controls(TREASURE_TOKEN, 0),
            ]),
    ];
}
