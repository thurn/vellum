// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Return {B}
//! Sorcery
//!
//! Return target creature card and all other cards with the same name as that card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All other cards with the same name as that card".
static OTHERS: Filter = Filter::SameNameAs(&target());

pub static CARD: CardDef = Printed::EchoingReturn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))
        .effect(&return_to_hand(Objects::And(
            &target(),
            &cards_in(Zone::Graveyard, &Players::You, OTHERS),
        )))])
    .card();
