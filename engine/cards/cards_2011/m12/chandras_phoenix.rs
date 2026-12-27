// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Phoenix {1}{R}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Whenever an opponent is dealt damage by a red instant or sorcery spell you control or by a red
//! planeswalker you control, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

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

pub static CARD: CardDef = Printed::ChandrasPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(
        &Trigger::deals_damage(
            Subject::A(RED_SPELL_OR_WALKER),
            Dealing::Any,
            DealtTo::Player,
        )
        .whose(Players::EachOpponent),
    )
    .in_zones(ZoneSet::GRAVEYARD)
    .effect(&return_to_hand(this()))])
    .card();
