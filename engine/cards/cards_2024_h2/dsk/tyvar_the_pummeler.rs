// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyvar, the Pummeler {1}{G}{G}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! Tap another untapped creature you control: Tyvar gains indestructible until end of turn. Tap it.
//! {3}{G}{G}: Creatures you control get +X/+X until end of turn, where X is the greatest power
//! among creatures you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

const GREATEST_POWER: Amount =
    Amount::Greatest(Stat::Power, &permanents(creature_you_control()));

pub static CARD: CardDef = Printed::TyvarThePummeler
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                other: true,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
        Ability::activated(Cost::mana(mana("{3}{G}{G}"))).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::plus_pt_by(&GREATEST_POWER, &GREATEST_POWER)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
