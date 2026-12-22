// Generated from the card store by `just card header`: notes go below the end marker.
//! Frolicking Familiar {2}{U}
//! Creature — Otter Wizard, 2/2
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
//!
//! Blow Off Steam {R}
//! Instant — Adventure
//!
//! Blow Off Steam deals 1 damage to any target. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft 14ca90131ff1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FrolickingFamiliar,
    PrintedShape::FrolickingFamiliar,
    &[
        Printed::FrolickingFamiliar
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                    &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                ),
            ]),
        Printed::BlowOffSteam.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))]),
    ],
);
