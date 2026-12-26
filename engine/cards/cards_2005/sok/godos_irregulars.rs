// Generated from the card store by `just card header`: notes go below the end marker.
//! Godo's Irregulars {R}
//! Creature — Human Warrior, 1/1
//!
//! {R}: This creature deals 1 damage to target creature blocking it.
// End of the generated card header.
// Provisional (unread a68d93031b9d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodosIrregulars
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
