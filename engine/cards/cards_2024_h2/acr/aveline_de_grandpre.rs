// Generated from the card store by `just card header`: notes go below the end marker.
//! Aveline de Grandpré {2}{G}{G}
//! Legendary Creature — Human Assassin, 3/3
//!
//! Deathtouch
//! Whenever a creature you control with deathtouch deals combat damage to a player, put that many
//! +1/+1 counters on that creature.
//! Disguise {B}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AvelineDeGrandpre
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::deals_damage(
        Subject::A(Filter::All(&[
            creature(),
            yours(),
            Filter::Keywords(Keywords::DEATHTOUCH),
        ])),
        Dealing::Combat,
        DealtTo::Player,
    ))
    .effect(&Effect::AddCounters {
        objects: that_card(),
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    })])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{B}{G}")))])
    .card();
