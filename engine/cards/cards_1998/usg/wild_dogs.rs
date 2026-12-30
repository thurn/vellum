// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Dogs {G}
//! Creature — Dog, 2/1
//!
//! At the beginning of your upkeep, if a player has more life than each other player, the player
//! with the most life gains control of this creature.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::{A_PLAYER_HAS_MOST_LIFE, THE_PLAYER_WITH_MOST_LIFE};

pub static CARD: CardDef = Printed::WildDogs
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&A_PLAYER_HAS_MOST_LIFE)
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&THE_PLAYER_WITH_MOST_LIFE)],
                Duration::Indefinite,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOGS: &str = Card::WildDogs;
    const BOLT: &str = Card::LightningBolt;

    const BASE: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PostcombatMain)
        .battlefield(P0, &[DOGS, Card::Mountain]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("The player with the most life gains control of Wild Dogs")
            .life(P1, 21)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                Resolve,
                THEM.controls(DOGS, 1),
            ]),
        BASE.titled("Wild Dogs doesn't trigger while the most life is tied")
            .actions(&[
                advance_to(3, TurnStep::Draw),
                stack(0),
                ME.controls(DOGS, 1),
            ]),
        BASE.titled("A tie for the most life as the ability resolves changes nothing")
            .interaction(&[BOLT])
            .hand(P0, &[BOLT])
            .life(P1, 23)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                Resolve,
                stack(0),
                ME.controls(DOGS, 1),
            ]),
        // "The player who had the most life as the ability triggered doesn't have to be the same
        // player as the one who has the most life as the ability resolves."
        BASE.titled("The player with the most life as the ability resolves gets Wild Dogs")
            .interaction(&[BOLT])
            .seats(3)
            .at(3, P2, TurnStep::PostcombatMain)
            .hand(P0, &[BOLT])
            .life(P1, 22)
            .life(P2, 21)
            .actions(&[
                advance_to(4, TurnStep::Upkeep),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                Resolve,
                Player(P2).controls(DOGS, 1),
                THEM.controls(DOGS, 0),
            ]),
    ];
}
