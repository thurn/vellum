// Generated from the card store by `just card header`: notes go below the end marker.
//! Lively Dirge {1}{B}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Search your library for a card, put it into your graveyard, then shuffle.
//! + {2} — Return up to two creature cards with total mana value 4 or less from your graveyard to
//!   the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivelyDirge
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(&search(you(), Filter::Any, Found::IntoGraveyard), &[]).costed(mana("{1}"), None),
        Mode::new(
            &sequence(&[
                choose_up_to_total(
                    you(),
                    cards_in(Zone::Graveyard, &you(), creature()),
                    2,
                    (Stat::ManaValue, &Amount::Fixed(4)),
                    Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
                ),
                return_to_battlefield(those()),
            ]),
            &[],
        )
        .costed(mana("{2}"), None),
    ]))])
    .card();
