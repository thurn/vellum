// Generated from the card store by `just card header`: notes go below the end marker.
//! Meandering Towershell {3}{G}{G}
//! Creature — Turtle, 5/9
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Whenever this creature attacks, exile it. Return it to the battlefield under your control tapped
//! and attacking at the beginning of the declare attackers step on your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::MeanderingTowershell
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .effect(&sequence(&[exile(this()), delay_with(1, those())])),
        Ability::triggered(&Trigger::your_next_turn_step(TurnStep::DeclareAttackers)).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: Some(Players::You),
                tapped: true,
                linked: false,
                attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
