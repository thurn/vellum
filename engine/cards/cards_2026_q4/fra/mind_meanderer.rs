// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Meanderer {3}{G}{U}{U}
//! Creature — Bird Fish Illusion, 4/4
//!
//! Flying
//! This creature has vigilance as long as you control a Jace planeswalker.
//! When this creature enters, it fights up to one target creature an opponent controls. (Each deals
//! damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread e7c086849069, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindMeanderer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Subtype(Subtype::Jace),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&fight(this(), target())),
    ])
    .card();
