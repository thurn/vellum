// Generated from the card store by `just card header`: notes go below the end marker.
//! Adeliz, the Cinder Wind {1}{U}{R}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Flying, haste
//! Whenever you cast an instant or sorcery spell, Wizards you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft b76949578cf2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdelizTheCinderWind
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Wizard),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
