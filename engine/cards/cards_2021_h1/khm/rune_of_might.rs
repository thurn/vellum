// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune of Might {1}{G}
//! Enchantment — Aura Rune
//!
//! Enchant permanent
//! When this Aura enters, draw a card.
//! As long as enchanted permanent is a creature, it gets +1/+1 and has trample.
//! As long as enchanted permanent is an Equipment, it has "Equipped creature gets +1/+1 and has
//! trample."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneOfMight
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Any)),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Subtype(Subtype::Equipment),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[
        Wording::of(2).refers(&[(1, Reference::It)]),
        Wording::of(3).refers(&[(1, Reference::It)]),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
