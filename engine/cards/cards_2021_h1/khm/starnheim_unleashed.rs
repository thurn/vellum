// Generated from the card store by `just card header`: notes go below the end marker.
//! Starnheim Unleashed {2}{W}{W}
//! Sorcery
//!
//! Create a 4/4 white Angel Warrior creature token with flying and vigilance. If this spell was
//! foretold, create X of those tokens instead.
//! Foretell {X}{X}{W} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Starnheim Unleashed
static ANGEL_WARRIOR: CardDef = Token::AngelWarriorToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::StarnheimUnleashed
    .abilities(&[
        Ability::spell().effect(&if_else(
            Condition::Paid(CastingKind::Foretell),
            &create_tokens_arriving(you(), &ANGEL_WARRIOR, Amount::X, Arrival::NONE),
            &create_tokens(you(), &ANGEL_WARRIOR, 1),
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{X}{X}{W}"))])
    .card()
    .creating(&[&ANGEL_WARRIOR]);
