// Generated from the card store by `just card header`: notes go below the end marker.
//! Shameless Charlatan {1}{U}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "{2}{U}: This creature becomes a copy of another target
//! creature."
// End of the generated card header.
// Provisional (unread 676de30aaf69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamelessCharlatan
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{U}")))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&become_copy(this(), target(), Duration::Indefinite))])
    .card();
