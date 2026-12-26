// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Transport {3}
//! Artifact Creature — Construct, 2/1
//!
//! Prevent all combat damage that would be dealt to this creature by creatures blocking it.
// End of the generated card header.
// Provisional (unread c4cbbbb9041c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ArmoredTransport
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
            to: Some(Recipients::Permanents(Objects::This)),
            combat: Some(true),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
