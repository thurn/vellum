// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of the Tumbleweeds {1}{G}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Search your library for a basic land card or a Desert card, put it onto the battlefield,
//!   then shuffle.
//! + {3} — Create an X/X green Elemental creature token, where X is the number of lands you
//!   control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenG
    .abilities(&[Ability::sized_by_x()])
    .card();

const YOUR_LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

static SIZED_ELEMENTAL: SizedTokens = SizedTokens {
    player: Players::You,
    token: &ELEMENTAL,
    count: Amount::Fixed(1),
    size: Amount::Count(&YOUR_LANDS),
};

pub static CARD: CardDef = Printed::DanceOfTheTumbleweeds
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &search(
                you(),
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
                    Filter::Subtype(Subtype::Desert),
                ]),
                Found::OntoBattlefield,
            ),
            &[],
        )
        .costed(mana("{1}"), None),
        Mode::new(&Effect::CreateSizedTokens(&SIZED_ELEMENTAL), &[]).costed(mana("{3}"), None),
    ]))])
    .card()
    .creating(&[&ELEMENTAL]);
