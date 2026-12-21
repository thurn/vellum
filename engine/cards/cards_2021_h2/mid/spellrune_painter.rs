// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellrune Painter {2}{R}
//! Creature — Human Shaman Werewolf, 2/3
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of turn.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Spellrune Howler
//! Creature — Werewolf, 3/4
//!
//! Whenever you cast an instant or sorcery spell, this creature gets +2/+2 until end of turn.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Phase draft 341e67f89359: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SpellrunePainter,
    PrintedShape::SpellrunePainter,
    &[
        Printed::SpellrunePainter.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            ),
            Ability::daybound(),
        ]),
        Printed::SpellruneHowler.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
            Ability::nightbound(),
        ]),
    ],
);
