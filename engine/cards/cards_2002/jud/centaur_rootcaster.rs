// Generated from the card store by `just card header`: notes go below the end marker.
//! Centaur Rootcaster {3}{G}
//! Creature — Centaur Druid, 2/2
//!
//! Whenever this creature deals combat damage to a player, you may search your library for a basic
//! land card, put that card onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread f2bf20771f79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CentaurRootcaster
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
