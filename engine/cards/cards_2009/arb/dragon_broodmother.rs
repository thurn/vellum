// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Broodmother {2}{R}{R}{R}{G}
//! Creature — Dragon, 4/4
//!
//! Flying
//! At the beginning of each upkeep, create a 1/1 red and green Dragon creature token with flying
//! and devour 2. (As the token enters, you may sacrifice any number of creatures. It enters with
//! twice that many +1/+1 counters on it.)
// End of the generated card header.
// Provisional (unread 26f89fc7c383, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dragon Broodmother
static DRAGON: CardDef = Token::DragonToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::devour(2)])
    .card();

pub static CARD: CardDef = Printed::DragonBroodmother
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &DRAGON, 1)),
    ])
    .card()
    .creating(&[&DRAGON]);
