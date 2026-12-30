// Generated from the card store by `just card header`: notes go below the end marker.
//! The Eighth Doctor {4}{W}{U}
//! Legendary Creature — Time Lord Doctor, 4/4
//!
//! When The Eighth Doctor enters, mill three cards.
//! Once during each of your turns, you may play a historic land or cast a historic permanent spell
//! from your graveyard. If you do, it gains "If this permanent would leave the battlefield, exile
//! it instead of putting it anywhere else."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheEighthDoctor
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::play_matching_from_graveyard_each_turn(&GraveyardLandPlay {
            play: GraveyardPlay {
                spells: Filter::All(&[Filter::Historic, Filter::Types(Types::PERMANENT)]),
                changed: &[Modification::grant(0)],
            },
            lands: Filter::Historic,
        }),
    ])
    .grants(&[Ability::replacing(&Replacement::THIS_LEAVES_EXILED)])
    .card();
