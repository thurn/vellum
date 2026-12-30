// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ever-Changing 'Dane {W}{U}{B}
//! Legendary Creature — Shapeshifter, 3/3
//!
//! {1}, Sacrifice another creature: The Ever-Changing 'Dane becomes a copy of the sacrificed
//! creature, except it has this ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BECOME_COPY: Ability = Ability::activated(Cost::of(
    mana("{1}"),
    &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
))
.effect(&become_copy_except(
    this(),
    Objects::Paid(CostAction::Sacrifice),
    ExceptIx::new(0),
));

pub static CARD: CardDef = Printed::TheEverChangingDane
    .abilities(&[BECOME_COPY])
    .grants(&[BECOME_COPY])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
