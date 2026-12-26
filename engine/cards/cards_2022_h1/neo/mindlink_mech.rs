// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindlink Mech {2}{U}
//! Artifact — Vehicle, 4/3
//!
//! Flying
//! Whenever this Vehicle becomes crewed for the first time each turn, until end of turn, this
//! Vehicle becomes a copy of target nonlegendary creature that crewed it this turn, except it's
//! 4/3, it's a Vehicle artifact in addition to its other types, and it has flying.
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ExceptIx;

pub static CARD: CardDef = Printed::MindlinkMech
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_CREWED)
            .first_time_each_turn()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    Filter::CrewedOrSaddledThisThisTurn,
                ]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
        Ability::crew(1),
    ])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 3),
        CopyChange::AddSubtype(Subtype::Vehicle),
        CopyChange::AddCardTypes(Types::ARTIFACT),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .card();
