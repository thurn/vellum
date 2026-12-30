// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Herd {G}
//! Enchantment
//!
//! When an opponent plays a nonbasic land, if this permanent is an enchantment, it becomes a 3/3
//! Beast creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::HiddenHerd
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(TriggerEvent::PlaysLand, Subject::A(nonbasic_land()))
                .whose(Players::EachOpponent)
        },
    )
    .only_if(&Condition::Is(this(), Filter::Types(Types::ENCHANTMENT)))
    .effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::SetTypes(Types::CREATURE),
            Modification::SetSubtype(Subtype::Beast),
        ],
        Duration::Indefinite,
    ))])
    .card();
