// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikaeus, the Unhallowed {3}{B}{B}{B}
//! Legendary Creature — Zombie Cleric, 5/5
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Whenever a Human deals damage to you, destroy it.
//! Other non-Human creatures you control get +1/+1 and have undying. (When a creature with undying
//! dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control
//! with a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread e463a546edfd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MikaeusTheUnhallowed
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Subtype(Subtype::Human)),
            Players::You,
            false,
        ))
        .effect(&destroy(that_card())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::undying()])
    .card();
