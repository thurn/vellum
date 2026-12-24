// Generated from the card store by `just card header`: notes go below the end marker.
//! The Unbeatable Squirrel Girl {1}{G}{G}{G}
//! Legendary Creature — Squirrel Human Hero, 4/4
//!
//! Do You Like Squirrels? — Whenever The Unbeatable Squirrel Girl enters or attacks, create a 1/1
//! green Squirrel creature token.
//! I LOVE Squirrels! — {1}{G}{G}{G}: Create X 1/1 green Squirrel creature tokens, where X is the
//! number of Squirrels you control.
// End of the generated card header.
// Provisional (unread 19b68faedf91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Unbeatable Squirrel Girl
static SQUIRREL: CardDef = Token::SquirrelToken.card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &SQUIRREL, 1);

pub static CARD: CardDef = Printed::TheUnbeatableSquirrelGirl
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{1}{G}{G}{G}")))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &SQUIRREL,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Squirrel),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            )),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Do You Like Squirrels?"),
        FlavorWord::new(2, "I LOVE Squirrels!"),
    ])
    .card()
    .creating(&[&SQUIRREL]);
