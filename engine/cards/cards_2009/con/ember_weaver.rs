// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Weaver {2}{G}
//! Creature — Spider, 2/3
//!
//! Reach (This creature can block creatures with flying.)
//! As long as you control a red permanent, this creature gets +1/+0 and has first strike.
// End of the generated card header.
// Phase draft bf10b1e4a68d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
