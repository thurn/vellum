// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of Immolation {1}{R}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 red Elemental creature token, then attach this
//! Equipment to it.
//! Equipped creature has "Sacrifice this creature: It deals 1 damage to any target."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d5d9efc3c63b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mask of Immolation
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::MaskOfImmolation
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::Name), (2, Reference::It)]),
        Wording::of(1).refers(&[(2, Reference::It)]),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card()
    .creating(&[&ELEMENTAL]);
