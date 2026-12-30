// Generated from the card store by `just card header`: notes go below the end marker.
//! Loot Dispute {3}{R}
//! Enchantment
//!
//! When this enchantment enters, you take the initiative and create a Treasure token.
//! Whenever you attack the player who has the initiative, create a Treasure token.
//! Loud Ruckus — Whenever you complete a dungeon, create a 5/5 red Dragon creature token with
//! flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LootDispute
    .abilities(&[
        when_enters(&sequence(&[
            take_initiative(you()),
            create_tokens(you(), &TREASURE, 1),
        ])),
        Ability::triggered(&Trigger::attack(Players::You))
            .triggers_while(&Condition::AttackingDesignation(
                PlayerDesignation::Initiative,
            ))
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&Trigger::completes_dungeon(Players::You)).effect(&create_tokens(
            you(),
            &DRAGON,
            1,
        )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Loud Ruckus")])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
        &DRAGON,
    ]);
