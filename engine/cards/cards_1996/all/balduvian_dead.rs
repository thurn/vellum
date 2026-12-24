// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Dead {3}{B}
//! Creature — Zombie, 2/3
//!
//! {2}{R}, Exile a creature card from your graveyard: Create a 3/1 black and red Graveborn creature
//! token with haste. Sacrifice it at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 8440b6f759c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Balduvian Dead
static GRAVEBORN: CardDef = Token::GravebornToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::BalduvianDead
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&sequence(&[
            create_tokens(you(), &GRAVEBORN, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&GRAVEBORN]);
