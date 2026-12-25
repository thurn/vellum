// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant, Archangel {3}{W}{W}
//! Legendary Creature — Angel, 3/3
//!
//! Flying, vigilance
//! Radiant gets +1/+1 for each other creature on the battlefield with flying.
// End of the generated card header.
// Provisional (unread fb9d07dd1066, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantArchangel
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])))),
            PtSigns::Plus,
        )],
    })])
    .card();
