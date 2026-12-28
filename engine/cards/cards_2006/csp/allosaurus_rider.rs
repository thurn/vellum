// Generated from the card store by `just card header`: notes go below the end marker.
//! Allosaurus Rider {5}{G}{G}
//! Creature — Elf Warrior, 1+*/1+*
//!
//! You may exile two green cards from your hand rather than pay this spell's mana cost.
//! Allosaurus Rider's power and toughness are each equal to 1 plus the number of lands you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Amount = Amount::Plus(
    1,
    &Amount::Count(&permanents(Filter::All(&[
        land(),
        Filter::Whose(&Players::You),
    ]))),
);

pub static CARD: CardDef = Printed::AllosaurusRider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&LANDS, &LANDS)],
    })])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(
            2,
            Zone::Hand,
            Filter::Colors(Colors::GREEN),
        )],
    }])
    .card();
