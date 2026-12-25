// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Armadillo {W}
//! Creature — Armadillo, 0/4
//!
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! {3}{W}: This creature gets +X/+0 until end of turn, where X is its toughness.
// End of the generated card header.
// Provisional (unread 3a03d24fc68e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredArmadillo
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Toughness(Objects::This),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
