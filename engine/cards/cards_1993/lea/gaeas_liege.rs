// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Liege {3}{G}{G}{G}
//! Creature — Avatar, */*
//!
//! As long as Gaea's Liege isn't attacking, its power and toughness are each equal to the number of
//! Forests you control. As long as Gaea's Liege is attacking, its power and toughness are each
//! equal to the number of Forests defending player controls.
//! {T}: Target land becomes a Forest until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOREST: Filter = Filter::Subtype(Subtype::Forest);

/// The Forests of the defending player while this is attacking, and yours while it isn't.
static FORESTS: Amount = Amount::If {
    condition: &Condition::Is(Objects::This, Filter::Attacking),
    then: &Amount::Count(&permanents(Filter::All(&[
        FOREST,
        Filter::Whose(&Players::DefendingPlayer),
    ]))),
    otherwise: &Amount::Count(&permanents(Filter::All(&[FOREST, yours()]))),
};

pub static CARD: CardDef = Printed::GaeasLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&FORESTS, &FORESTS)],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
            .effect(&modify(
                target(),
                &[Modification::SetLandTypes(BasicLandTypes::FOREST)],
                Duration::WhileSource(SourceBound::UNTIL_LEAVES),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
