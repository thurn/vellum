// Generated from the card store by `just card header`: notes go below the end marker.
//! Mourning Patrol {2}{W}
//! Creature — Human Soldier, 2/3
//!
//! Vigilance
//! Disturb {3}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Morning Apparition
//! Creature — Spirit Soldier, 2/1
//!
//! Flying, vigilance
//! If Morning Apparition would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MourningPatrol,
    PrintedShape::MourningPatrol,
    &[
        Printed::MourningPatrol
            .keywords(Keywords::VIGILANCE)
            .casting(&[CastingOption::Disturb(mana("{3}{W}"))]),
        Printed::MorningApparition
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::replacing(&Replacement::put_into(
                &Filter::Named("Morning Apparition"),
                Zone::Graveyard,
                Zone::Exile,
            ))])
            .casting(&[CastingOption::Disturb(mana("{3}{W}"))]),
    ],
);
