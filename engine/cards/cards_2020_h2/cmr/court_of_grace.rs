// Generated from the card store by `just card header`: notes go below the end marker.
//! Court of Grace {2}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, you become the monarch.
//! At the beginning of your upkeep, create a 1/1 white Spirit creature token with flying. If you're
//! the monarch, create a 4/4 white Angel creature token with flying instead.
// End of the generated card header.
// Provisional (unread 0273a8a1fc64, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Court of Grace
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CourtOfGrace
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Holds(Players::You, PlayerDesignation::Monarch),
            &create_tokens(you(), &ANGEL, 1),
            &create_tokens(you(), &SPIRIT, 1),
        )),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH, &SPIRIT, &ANGEL]);
