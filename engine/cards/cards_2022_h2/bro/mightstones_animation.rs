// Generated from the card store by `just card header`: notes go below the end marker.
//! Mightstone's Animation {3}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! When this Aura enters, draw a card.
//! Enchanted artifact is a creature with base power and toughness 4/4 in addition to its other
//! types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightstonesAnimation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            ],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
