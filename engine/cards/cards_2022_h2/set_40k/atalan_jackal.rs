// Generated from the card store by `just card header`: notes go below the end marker.
//! Atalan Jackal {1}{R}{G}
//! Creature — Human Tyranid Scout, 2/2
//!
//! Trample, haste
//! Skilled Outrider — Whenever this creature deals combat damage to a player, you may search your
//! library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 0625caecf853, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtalanJackal
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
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
    .flavor_words(&[FlavorWord::new(0, "Skilled Outrider")])
    .card();
