// Generated from the card store by `just card header`: notes go below the end marker.
//! Diviner of Mist {4}{U}
//! Creature — Dragon, 4/5
//!
//! Flying
//! Whenever this creature attacks, mill four cards. You may cast an instant or sorcery spell from
//! your graveyard with mana value 4 or less without paying its mana cost. If that spell would be
//! put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinerOfMist
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        mill(you(), 4),
        may_cast_on(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[instant_or_sorcery(), mana_value_at_most(4)]),
            ),
            &const { CastTerms::FREE.exiled_instead() },
        ),
    ]))])
    .card();
