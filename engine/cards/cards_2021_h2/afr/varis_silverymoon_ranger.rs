// Generated from the card store by `just card header`: notes go below the end marker.
//! Varis, Silverymoon Ranger {1}{G}{G}
//! Legendary Creature — Human Elf Ranger, 3/3
//!
//! Reach, ward {1}
//! Whenever you cast a creature or planeswalker spell, venture into the dungeon. This ability
//! triggers only once each turn. (To venture into the dungeon, enter the first room or advance to
//! the next room.)
//! Whenever you complete a dungeon, create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::VarisSilverymoonRanger
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(
            &const {
                Trigger::casts(
                    Players::You,
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                )
            },
        )
        .triggers_once_each_turn()
        .effect(&venture(you())),
        Ability::triggered(&Trigger::completes_dungeon(Players::You)).effect(&create_tokens(
            you(),
            &WOLF,
            1,
        )),
    ])
    .card()
    .creating(&[
        &WOLF,
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
