// Generated from the card store by `just card header`: notes go below the end marker.
//! Sureshot Sower {1}{G}
//! Creature — Human Archer, 3/1
//!
//! Reach
//! {3}{G}, Discard this card: Destroy target creature with flying.
// End of the generated card header.
// Provisional (unread 767d6886587c, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SureshotSower
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
