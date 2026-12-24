// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Crypt {X}{B}{B}
//! Sorcery
//!
//! Return X target creature cards from your graveyard to your hand. You lose X life.
// End of the generated card header.
// Provisional (unread 71f04a682cc1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredCrypt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .card();
