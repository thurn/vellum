// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Weaver {2}{G}
//! Creature — Spider, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! As long as you control a red permanent, this creature gets +1/+0 and has first strike.
// End of the generated card header.
// Provisional (unread bf10b1e4a68d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberWeaver
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::RED),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
