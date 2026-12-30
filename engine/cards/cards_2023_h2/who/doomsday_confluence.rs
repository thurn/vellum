// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomsday Confluence {X}{X}{B}
//! Sorcery
//!
//! Choose X. You may choose the same mode more than once.
//! • Each player sacrifices a nonartifact creature of their choice.
//! • Create a 3/3 black Dalek artifact creature token with menace.
//! • Each opponent discards a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DALEK: CardDef = Token::DalekToken.keywords(Keywords::MENACE).card();

static CONFLUENCE: Modal = Modal::choose(
    ModeCount::exactly_x(),
    &[
        Mode::new(
            &sacrifice_chosen(
                each_player(),
                Filter::All(&[creature(), Filter::Not(&Filter::Types(Types::ARTIFACT))]),
                1,
            ),
            &[],
        ),
        Mode::new(&create_tokens(you(), &DALEK, 1), &[]),
        Mode::new(&discard(each_opponent(), 1), &[]),
    ],
)
.repeating();

pub static CARD: CardDef = Printed::DoomsdayConfluence
    .abilities(&[Ability::modal(&CONFLUENCE)])
    .card()
    .creating(&[&DALEK]);
