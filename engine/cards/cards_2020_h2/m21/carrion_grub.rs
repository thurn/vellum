// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Grub {3}{B}
//! Creature — Insect, 0/5
//!
//! This creature gets +X/+0, where X is the greatest power among creature cards in your graveyard.
//! When this creature enters, mill four cards. (Put the top four cards of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionGrub
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Greatest(
                    Stat::Power,
                    &cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    ),
                ),
                &Amount::Fixed(0),
            )],
        })
        .where_x(),
        when_enters(&mill(you(), 4)),
    ])
    .card();
