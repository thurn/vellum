// Generated from the card store by `just card header`: notes go below the end marker.
//! Valeria Richards, Precocious {3}{U}
//! Legendary Creature — Human Scientist Hero, 3/3
//!
//! Noncreature spells you cast cost {1} less to cast.
//! Whenever you cast your first noncreature spell each turn, draw a card.
// End of the generated card header.
// Provisional (unread a3873aef7612, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValeriaRichardsPrecocious
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
            SpellCost::Less(1),
        )),
        Ability::triggered(
            &Trigger::casts(Players::You, noncreature()).numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
