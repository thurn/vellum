// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungry Ridgewolf {1}{R}
//! Creature — Wolf, 2/2
//!
//! As long as you control another Wolf or Werewolf, this creature gets +1/+0 and has trample.
// End of the generated card header.
// Provisional (unread 0063f3796248, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HungryRidgewolf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
