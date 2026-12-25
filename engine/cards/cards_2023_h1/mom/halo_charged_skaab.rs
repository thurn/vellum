// Generated from the card store by `just card header`: notes go below the end marker.
//! Halo-Charged Skaab {4}{U}
//! Creature — Zombie, 4/4
//!
//! When this creature enters, each player mills two cards. Then you may put an instant, sorcery, or
//! battle card from your graveyard on top of your library. (To mill two cards, a player puts the
//! top two cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HaloChargedSkaab
    .abilities(&[when_enters(&sequence(&[
        mill(each_player(), 2),
        may_choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &you(),
                Filter::AnyOf(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Types(Types::SORCERY),
                    Filter::Types(Types::BATTLE),
                ]),
            ),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::OnTop, Place::None),
        ),
        put_into_library(those(), LibraryPosition::Top),
    ]))])
    .card();
