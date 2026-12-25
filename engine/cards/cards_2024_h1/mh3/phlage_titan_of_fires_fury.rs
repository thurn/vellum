// Generated from the card store by `just card header`: notes go below the end marker.
//! Phlage, Titan of Fire's Fury {1}{R}{W}
//! Legendary Creature — Elder Giant, 6/6
//!
//! When Phlage enters, sacrifice it unless it escaped.
//! Whenever Phlage enters or attacks, it deals 3 damage to any target and you gain 3 life.
//! Escape—{R}{R}{W}{W}, Exile five other cards from your graveyard. (You may cast this card from
//! your graveyard for its escape cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhlageTitanOfFiresFury
    .abilities(&[
        when_enters(&if_then(
            Condition::Not(&Condition::Paid(CastingKind::Escape)),
            &sacrifice(this()),
        )),
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                gain_life(you(), 3),
            ])),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{R}{R}{W}{W}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();
