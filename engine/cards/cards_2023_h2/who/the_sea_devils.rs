// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sea Devils {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Create a 2/2 green Alien Salamander creature token with islandwalk. (It can't be blocked
//! as long as defending player controls an Island.)
//! III — Until end of turn, whenever a Salamander deals combat damage to a player, it deals that
//! much damage to target creature that player controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
// Token printings as made by: The Sea Devils
static ALIEN_SALAMANDER: CardDef = Token::AlienSalamanderToken
    .keywords(Keywords::ISLANDWALK)
    .card();

pub static CARD: CardDef = Printed::TheSeaDevils
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&create_tokens(you(), &ALIEN_SALAMANDER, 1)),
        Ability::chapter(3).effect(&grant_trigger(2)),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Subtype(Subtype::Salamander)),
                Dealing::Combat,
                DealtTo::Player,
            )
            .until(Duration::EndOfTurn),
        )
        .target(
            &TargetSpec::permanent(Filter::Types(Types::CREATURE)).that_player_controls(),
        )
        .effect(&Effect::DealDamageFrom {
            from: Objects::TriggeredOn,
            to: &Recipients::Permanents(target()),
            amount: Amount::Carried,
        }),
    ])
    .card()
    .creating(&[&ALIEN_SALAMANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEVILS: &str = Card::TheSeaDevils;
    const SALAMANDER: &str = "Alien Salamander Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The controller's own creature is no legal target: only the damaged player's is.
        Scenario::new("The Sea Devils' Salamander deals its damage to the damaged player's creature")
            .interaction(&[Card::HillGiant])
            .permanents(
                P0,
                &[
                    Permanent::new(DEVILS).counters(CounterKind::Lore, 2),
                    Permanent::token(SALAMANDER),
                    Permanent::new(Card::HillGiant),
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears, Card::Island])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.passes(),
                ME.attacks_with(SALAMANDER),
                ME.done_attacking(),
                advance_to(3, TurnStep::CombatDamage),
                Resolve,
                THEM.controls(Card::GrizzlyBears, 0),
                ME.controls(Card::HillGiant, 1),
            ]),
    ];
}
