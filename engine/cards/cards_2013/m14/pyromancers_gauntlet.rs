// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancer's Gauntlet {5}
//! Artifact
//!
//! If a red instant or sorcery spell you control or a red planeswalker you control would deal
//! damage to a permanent or player, it deals that much damage plus 2 to that permanent or player
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RED_SPELL_OR_WALKER: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Colors(Colors::RED),
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::InZone(Zone::Stack),
        Filter::Whose(&Players::You),
    ]),
    Filter::All(&[
        Filter::Colors(Colors::RED),
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]),
]);

pub static CARD: CardDef = Printed::PyromancersGauntlet
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: RED_SPELL_OR_WALKER,
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();
