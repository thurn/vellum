// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Growth {3}{G}
//! Instant
//!
//! Search your library for a basic land card, put it onto the battlefield, then shuffle. Until end
//! of turn, that land becomes a 4/3 Insect creature with reach and haste. It's still a land.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::RampagingGrowth
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), BASIC_LAND, Found::OntoBattlefield),
        modify(
            those(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Insect),
                Modification::AddKeywords(Keywords::REACH.union(Keywords::HASTE)),
            ],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
