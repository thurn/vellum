// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull from the Grave {2}{B}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to your hand. You gain 2 life.
// End of the generated card header.
// Provisional (unread 5bd33a537f5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullFromTheGrave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 2)]))])
    .card();
