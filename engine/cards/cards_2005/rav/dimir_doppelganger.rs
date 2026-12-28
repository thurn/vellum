// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Doppelganger {1}{U}{B}
//! Creature — Shapeshifter, 0/2
//!
//! {1}{U}{B}: Exile target creature card from a graveyard. This creature becomes a copy of that
//! card, except it has this ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BECOME_COPY: Ability = Ability::activated(Cost::mana(mana("{1}{U}{B}")))
    .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
    .effect(&sequence(&[
        exile(target()),
        become_copy_except(this(), target(), ExceptIx::new(0)),
    ]));

pub static CARD: CardDef = Printed::DimirDoppelganger
    .abilities(&[BECOME_COPY])
    .grants(&[BECOME_COPY])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .card();
