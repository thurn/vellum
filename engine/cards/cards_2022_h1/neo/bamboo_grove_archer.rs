// Generated from the card store by `just card header`: notes go below the end marker.
//! Bamboo Grove Archer {1}{G}
//! Enchantment Creature — Snake Archer, 3/3
//!
//! Defender, reach
//! Channel — {4}{G}, Discard this card: Destroy target creature with flying.
// End of the generated card header.
// Provisional (unread 8e016c279b52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BambooGroveArcher
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::channel(mana("{4}{G}"))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
