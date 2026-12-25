// Generated from the card store by `just card header`: notes go below the end marker.
//! Flotsam {1}{G/U}
//! Instant
//!
//! Mill three cards. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
//!
//! Jetsam {4}{U/B}{U/B}
//! Sorcery
//!
//! Each opponent mills three cards, then you may cast a spell from each opponent's graveyard
//! without paying its mana cost. If a spell cast this way would be put into a graveyard, exile it
//! instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

const FREE_THEN_EXILED: CastTerms = CastTerms::FREE.exiled_instead();

static CAST_ONE: Effect = may_cast_on(
    Players::You,
    cards_in(Zone::Graveyard, &Players::ThatPlayer, Filter::Any),
    &FREE_THEN_EXILED,
);

pub static CARD: CardDef = card_with_shape(
    Card::FlotsamJetsam,
    PrintedShape::Flotsam,
    &[
        Printed::Flotsam
            .abilities(&[Ability::spell().effect(&sequence(&[mill(you(), 3), investigate()]))]),
        Printed::Jetsam.abilities(&[Ability::spell().effect(&sequence(&[
            mill(each_opponent(), 3),
            for_each_player(Players::EachOpponent, &CAST_ONE),
        ]))]),
    ],
)
.creating(&[&CLUE]);
