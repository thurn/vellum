// Generated from the card store by `just card header`: notes go below the end marker.
//! Temmet, Naktamun's Will {2}{W}{U}{B}
//! Legendary Creature — Zombie Wizard, 4/4
//!
//! Vigilance, menace
//! Whenever you attack, draw a card, then discard a card.
//! Whenever you draw a card, Zombies you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft b749e891e6de: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemmetNaktamunsWill
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
