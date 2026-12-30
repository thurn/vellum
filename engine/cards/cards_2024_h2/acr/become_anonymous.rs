// Generated from the card store by `just card header`: notes go below the end marker.
//! Become Anonymous {2}{U}{U}
//! Instant
//!
//! Exile target nontoken creature you own and the top two cards of your library in a face-down
//! pile, shuffle that pile, then cloak those cards. They enter tapped. (To cloak a card, put it
//! onto the battlefield face down as a 2/2 creature with ward {2}. Turn it face up any time for its
//! mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOP_TWO: Objects = top_of_library(&Players::You, 2);

pub static CARD: CardDef = Printed::BecomeAnonymous
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            nontoken(),
            Filter::Owned(&Players::You),
        ])))
        .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::CloakShuffledTapped(Objects::And(&target(), &TOP_TWO)),
        )))])
    .card();
