// Generated from the card store by `just card header`: notes go below the end marker.
//! Pet Avengers {3}{G}
//! Creature — Dragon Cat Dog Bird Frog Hero, 4/4
//!
//! Reach
//! Power-up — {6}{G}: Put a +1/+1 counter on this creature and create a 3/2 white Hero creature
//! token with vigilance. (Activate each power-up ability only once. Reduce the cost by its mana
//! cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread 2c90310fda04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pet Avengers
static HERO: CardDef = Token::HeroToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::PetAvengers
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{6}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &HERO, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&HERO]);
