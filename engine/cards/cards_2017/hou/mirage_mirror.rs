// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirage Mirror {3}
//! Artifact
//!
//! {2}: This artifact becomes a copy of target artifact, creature, enchantment, or land until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirageMirror
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT
                .union(Types::CREATURE)
                .union(Types::ENCHANTMENT)
                .union(Types::LAND),
        )))
        .effect(&become_copy(this(), target(), Duration::EndOfTurn))])
    .card();
