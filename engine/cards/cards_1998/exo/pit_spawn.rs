// Generated from the card store by `just card header`: notes go below the end marker.
//! Pit Spawn {4}{B}{B}{B}
//! Creature — Demon, 6/4
//!
//! First strike
//! At the beginning of your upkeep, sacrifice this creature unless you pay {B}{B}.
//! Whenever this creature deals damage to a creature, exile that creature.
// End of the generated card header.
// Provisional (unread 991fdba50bac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef =
    Printed::PitSpawn
        .keywords(Keywords::FIRST_STRIKE)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{B}{B}"))),
            Ability::triggered(&Trigger::deals_damage(
                Subject::This,
                Dealing::Any,
                DealtTo::Permanent(&creature()),
            ))
            .effect(&exile(that_card())),
        ])
        .card();
