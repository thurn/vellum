// Generated from the card store by `just card header`: notes go below the end marker.
//! Fisher's Talent {2}{G}{U}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's
//! a land card. Create a 1/1 blue Fish creature token if you revealed it this way. Then draw a
//! card.
//! {G}{U}: Level 2
//! If you would create a Fish token, create a 3/3 blue Shark creature token instead.
//! {2}{G}{U}: Level 3
//! If you would create a Shark token, create an 8/8 blue Octopus creature token instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, OCTOPUS};
use vellum_card::AddedToken;

static SHARK: CardDef = Token::SharkToken.card();

static UPKEEP: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    if_then(
        Condition::Is(those(), Filter::Types(Types::LAND)),
        &sequence(&[
            may(you(), &reveal(those())),
            if_then(if_you_do(), &create_tokens(you(), &FISH, 1)),
        ]),
    ),
    draw(you(), 1),
]);

pub static CARD: CardDef = Printed::FishersTalent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&UPKEEP),
        Ability::level(2, Cost::mana(mana("{G}{U}"))),
        Ability::replacing(&Replacement::tokens_become_one_of_each(
            &[Subtype::Fish],
            &[AddedToken(&SHARK)],
        ))
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{2}{G}{U}"))),
        Ability::replacing(&Replacement::tokens_become_one_of_each(
            &[Subtype::Shark],
            &[AddedToken(&OCTOPUS)],
        ))
        .at_class_level(3),
    ])
    .card()
    .creating(&[&FISH, &SHARK, &OCTOPUS]);
