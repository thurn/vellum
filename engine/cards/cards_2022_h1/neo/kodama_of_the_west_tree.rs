// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama of the West Tree {2}{G}
//! Legendary Creature — Spirit, 3/3
//!
//! Reach
//! Modified creatures you control have trample. (Equipment, Auras you control, and counters are
//! modifications.)
//! Whenever a modified creature you control deals combat damage to a player, search your library
//! for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Modified creature you control".
const MODIFIED_CREATURE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Modified,
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::KodamaOfTheWestTree
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(MODIFIED_CREATURE_YOU_CONTROL),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(MODIFIED_CREATURE_YOU_CONTROL),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&search(
            you(),
            Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .card();
