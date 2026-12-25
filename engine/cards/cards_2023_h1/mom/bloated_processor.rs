// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloated Processor {2}{B}
//! Creature — Phyrexian, 3/2
//!
//! Sacrifice another Phyrexian: Put a +1/+1 counter on this creature.
//! When this creature dies, incubate X, where X is its power. (Create an Incubator token with X
//! +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian
//! artifact creature.)
// End of the generated card header.
// Provisional (unread a3d51e4765cd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloatedProcessor
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Subtype(Subtype::Phyrexian),
        )]))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Power(
                Objects::This,
            )))),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
