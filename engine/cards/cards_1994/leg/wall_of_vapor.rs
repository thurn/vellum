// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Vapor {3}{U}
//! Creature — Wall, 0/1
//!
//! Defender (This creature can't attack.)
//! Prevent all damage that would be dealt to this creature by creatures it's blocking.
// End of the generated card header.
// Provisional (unread 0d383797eb28, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::WallOfVapor
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::BlockedBy, &this()),
            ]),
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
