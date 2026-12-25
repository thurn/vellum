// Generated from the card store by `just card header`: notes go below the end marker.
//! One with Nature {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals combat damage to a player, you may search your library for a
//! basic land card, put that card onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 6ffb709ae948, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::OneWithNature
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(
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
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
