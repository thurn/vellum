// Generated from the card store by `just card header`: notes go below the end marker.
//! Terrarion {1}
//! Artifact
//!
//! This artifact enters tapped.
//! {2}, {T}, Sacrifice this artifact: Add two mana in any combination of colors.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread 9e55eaadb0b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terrarion
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(
            Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        ),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
