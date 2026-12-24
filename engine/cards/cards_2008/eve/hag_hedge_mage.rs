// Generated from the card store by `just card header`: notes go below the end marker.
//! Hag Hedge-Mage {2}{B/G}
//! Creature — Hag Shaman, 2/2
//!
//! When this creature enters, if you control two or more Swamps, you may have target player discard
//! a card.
//! When this creature enters, if you control two or more Forests, you may put target card from your
//! graveyard on top of your library.
// End of the generated card header.
// Provisional (unread 39c613faaa9c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HagHedgeMage
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::player())
            .effect(&may(you(), &discard(target_player(), 1))),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&may(
                you(),
                &put_into_library(target(), LibraryPosition::Top),
            )),
    ])
    .card();
