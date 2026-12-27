// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptoplasm {1}{U}{U}
//! Creature — Shapeshifter, 2/2
//!
//! At the beginning of your upkeep, you may have this creature become a copy of another target
//! creature, except it has this ability.
// End of the generated card header.
// Provisional (unread e9783df0e2b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cryptoplasm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&may(
                you(),
                &become_copy_except(this(), target(), ExceptIx::new(0)),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&may(
                you(),
                &become_copy_except(this(), target(), ExceptIx::new(0)),
            )),
    ])
    .card();
