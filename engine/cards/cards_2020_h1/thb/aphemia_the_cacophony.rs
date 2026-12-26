// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphemia, the Cacophony {1}{B}
//! Legendary Enchantment Creature — Harpy, 2/1
//!
//! Flying
//! At the beginning of your end step, you may exile an enchantment card from your graveyard. If you
//! do, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aphemia, the Cacophony
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::AphemiaTheCacophony
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), Filter::Types(Types::ENCHANTMENT)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
            ]),
            if_then(Condition::Did, &create_tokens(you(), &ZOMBIE, 1)),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);
