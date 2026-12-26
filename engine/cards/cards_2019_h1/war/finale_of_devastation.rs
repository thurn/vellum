// Generated from the card store by `just card header`: notes go below the end marker.
//! Finale of Devastation {X}{G}{G}
//! Sorcery
//!
//! Search your library and/or graveyard for a creature card with mana value X or less and put it
//! onto the battlefield. If you search your library this way, shuffle. If X is 10 or more,
//! creatures you control get +X/+X and gain haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinaleOfDevastation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::SearchZones {
            searcher: you(),
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::All(&[
                creature(),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::X),
            ]),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefield,
            either: true,
        },
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(10)),
            &modify(
                permanents(creature_you_control()),
                &[
                    Modification::plus_pt_by(&Amount::X, &Amount::X),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
