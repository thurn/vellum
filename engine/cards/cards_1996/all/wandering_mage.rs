// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Mage {W}{U}{B}
//! Creature — Human Cleric Wizard, 0/3
//!
//! {W}, Pay 1 life: Prevent the next 2 damage that would be dealt to target creature this turn.
//! {U}: Prevent the next 1 damage that would be dealt to target Cleric or Wizard creature this
//! turn.
//! {B}, Put a -1/-1 counter on a creature you control: Prevent the next 2 damage that would be
//! dealt to target player or planeswalker this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WanderingMage
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::Life(1)]))
            .target(&TargetSpec::creature())
            .effect(&prevent_next_damage(Recipients::Permanents(target()), 2)),
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::All(&[creature(), Filter::Subtype(Subtype::Cleric)]),
                Filter::All(&[creature(), Filter::Subtype(Subtype::Wizard)]),
            ])))
            .effect(&prevent_next_damage(Recipients::Permanents(target()), 1)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::blight(1)]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2)),
    ])
    .card();
