// Generated from the card store by `just card header`: notes go below the end marker.
//! Grenzo, Havoc Raiser {R}{R}
//! Legendary Creature — Goblin Rogue, 2/2
//!
//! Whenever a creature you control deals combat damage to a player, choose one —
//! • Goad target creature that player controls.
//! • Exile the top card of that player's library. Until end of turn, you may cast that card and you
//! may spend mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &goad(target()),
        &[TargetSpec::one(TargetKind::Permanent, creature()).that_player_controls()],
    ),
    Mode::new(
        &sequence(&[
            exile(top_of_library(&that_player(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.any_color(),
            ),
        ]),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::GrenzoHavocRaiser
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(creature_you_control()),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .choosing(&MODES)])
    .card();
