// Generated from the card store by `just card header`: notes go below the end marker.
//! Mizzium Transreliquat {3}
//! Artifact
//!
//! {3}: This artifact becomes a copy of target artifact until end of turn.
//! {1}{U}{R}: This artifact becomes a copy of target artifact, except it has this ability.
// End of the generated card header.
// Provisional (unread 7367e6347ae4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MizziumTransreliquat
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&become_copy(this(), target(), Duration::EndOfTurn)),
        Ability::activated(Cost::mana(mana("{1}{U}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&become_copy_except(this(), target(), ExceptIx::new(0))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[Ability::activated(Cost::mana(mana("{1}{U}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&become_copy_except(this(), target(), ExceptIx::new(0)))])
    .card();
