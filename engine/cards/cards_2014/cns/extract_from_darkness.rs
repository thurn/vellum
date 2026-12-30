// Generated from the card store by `just card header`: notes go below the end marker.
//! Extract from Darkness {3}{U}{B}
//! Sorcery
//!
//! Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield
//! under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtractFromDarkness
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(each_player(), 2),
        sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Types(Types::CREATURE),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
