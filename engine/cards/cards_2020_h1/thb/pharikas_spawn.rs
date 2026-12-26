// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharika's Spawn {3}{B}
//! Creature — Gorgon, 3/4
//!
//! Escape—{5}{B}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with two +1/+1 counters on it. When it enters this way, each opponent
//! sacrifices a non-Gorgon creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PharikasSpawn
    .abilities(&[
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Escape))
            .effect(&sacrifice_chosen(
                each_opponent(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Gorgon)),
                ]),
                1,
            )),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{5}{B}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
