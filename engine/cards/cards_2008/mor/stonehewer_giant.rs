// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonehewer Giant {3}{W}{W}
//! Creature — Giant Warrior, 4/4
//!
//! Vigilance
//! {1}{W}, {T}: Search your library for an Equipment card, put it onto the battlefield, attach it
//! to a creature you control, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonehewerGiant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&sequence(&[
            search(
                you(),
                Filter::Subtype(Subtype::Equipment),
                Found::KeepWithoutShuffle,
            ),
            put_onto_attached(
                &onto_battlefield(those()),
                &Filter::All(&[creature(), yours()]),
            ),
            shuffle(you()),
        ])),
    ])
    .card();
