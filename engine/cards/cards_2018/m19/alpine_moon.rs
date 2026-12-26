// Generated from the card store by `just card header`: notes go below the end marker.
//! Alpine Moon {R}
//! Enchantment
//!
//! As this enchantment enters, choose a nonbasic land card name.
//! Lands your opponents control with the chosen name lose all land types and abilities, and they
//! gain "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlpineMoon
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonbasic_land())),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::EachOpponent),
                Filter::Chosen(ChosenKind::CardName),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseLandTypes,
                Modification::LoseAllAbilities,
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
