// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace, Ingenious Mind-Mage {4}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 5
//!
//! +1: Draw a card.
//! +1: Untap all creatures you control.
//! −9: Gain control of up to three target creatures.
// End of the generated card header.
// Provisional (unread c8b8ac7f1170, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaceIngeniousMindMage
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(1)).effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
        Ability::activated(Cost::loyalty(-9))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();
