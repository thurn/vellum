// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Avatar {4}{W}{W}{W}
//! Creature — Avatar, */*
//!
//! Serra Avatar's power and toughness are each equal to your life total.
//! When Serra Avatar is put into a graveyard from anywhere, shuffle it into its owner's library.
// End of the generated card header.
// Provisional (unread d512be5bd5ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAvatar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Life(Players::You),
                &Amount::Life(Players::You),
            )],
        }),
        Ability::triggered(&const { Trigger::put_into_graveyard(Players::EachPlayer, None) })
            .effect(&shuffle_into(Players::OwnerOf(this()), this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
