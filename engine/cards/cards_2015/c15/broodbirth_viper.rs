// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodbirth Viper {4}{U}
//! Creature — Snake, 3/3
//!
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
//! Whenever this creature deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroodbirthViper
    .abilities(&[
        Ability::myriad(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VIPER: &str = Card::BroodbirthViper;

    const POD: Scenario = Scenario::new("pod")
        .seats(4)
        .library(P0, &[Card::Island; 4])
        .battlefield(P0, &[VIPER]);

    const AT_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("A token for each other opponent, and each hit may draw or not")
            .actions(&[
                ME.attacks_with(VIPER),
                AT_THEM,
                Resolve,
                ME.yes(),
                ME.yes(),
                ME.controls(VIPER, 3),
                ME.chooses(DecisionKind::TriggerOrder, VIPER),
                ME.chooses(DecisionKind::TriggerOrder, VIPER),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.yes(),
                Resolve,
                ME.no(),
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Hand, 2),
                THEM.life(17),
                Player(P2).life(17),
                Player(P3).life(17),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(VIPER, 1),
            ]),
        POD.titled("A token may be made for one other opponent and not the next")
            .actions(&[
                ME.attacks_with(VIPER),
                AT_THEM,
                Resolve,
                ME.no(),
                ME.yes(),
                ME.controls(VIPER, 2),
                ME.chooses(DecisionKind::TriggerOrder, VIPER),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.no(),
                Resolve,
                ME.no(),
                ME.has_cards(Zone::Hand, 0),
                THEM.life(17),
                Player(P2).life(20),
                Player(P3).life(17),
            ]),
    ];
}
