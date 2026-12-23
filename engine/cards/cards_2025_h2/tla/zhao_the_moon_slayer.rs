// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhao, the Moon Slayer {1}{R}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Menace
//! Nonbasic lands enter tapped.
//! {7}: Put a conqueror counter on Zhao.
//! As long as Zhao has a conqueror counter on him, nonbasic lands are Mountains. (They lose all
//! other land types and abilities and have "{T}: Add {R}.")
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBASIC: Filter =
    Filter::All(&[land(), Filter::Not(&Filter::Supertypes(Supertypes::BASIC))]);

pub static CARD: CardDef = Printed::ZhaoTheMoonSlayer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::replacing(&Replacement::enter_tapped(&NONBASIC)),
        Ability::activated(Cost::mana(mana("{7}"))).effect(&add_counters(
            this(),
            CounterKind::Conqueror,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(NONBASIC),
            condition: Some(Condition::Compare(
                Amount::Counters(this(), CounterKind::Conqueror),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::SetLandTypes(BasicLandTypes::MOUNTAIN)],
        }),
    ])
    .card();
