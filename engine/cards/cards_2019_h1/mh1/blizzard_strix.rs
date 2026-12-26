// Generated from the card store by `just card header`: notes go below the end marker.
//! Blizzard Strix {4}{U}
//! Snow Creature — Bird, 3/2
//!
//! Flash
//! Flying
//! When this creature enters, if you control another snow permanent, exile target permanent other
//! than this creature. Return that card to the battlefield under its owner's control at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlizzardStrix
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Supertypes(Supertypes::SNOW),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
