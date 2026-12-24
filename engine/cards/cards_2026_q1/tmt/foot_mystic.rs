// Generated from the card store by `just card header`: notes go below the end marker.
//! Foot Mystic {3}{B}
//! Creature — Human Ninja Warlock, 2/4
//!
//! Lifelink
//! Disappear — When this creature enters, if a permanent left the battlefield under your control
//! this turn, create a 1/1 black Ninja creature token.
// End of the generated card header.
// Provisional (unread cfc87669fab5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Foot Mystic
static NINJA: CardDef = Token::NinjaToken.card();

pub static CARD: CardDef = Printed::FootMystic
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &NINJA, 1))])
    .flavor_words(&[FlavorWord::new(0, "Disappear")])
    .card()
    .creating(&[&NINJA]);
