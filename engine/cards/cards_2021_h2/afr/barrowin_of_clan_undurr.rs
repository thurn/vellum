// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrowin of Clan Undurr {2}{W}{B}
//! Legendary Creature — Dwarf Cleric, 3/3
//!
//! When Barrowin enters, venture into the dungeon. (Enter the first room or advance to the next
//! room.)
//! Whenever Barrowin attacks, return up to one creature card with mana value 3 or less from your
//! graveyard to the battlefield if you've completed a dungeon.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VENTURE: &[&CardDef] = &[
    &crate::tafr::lost_mine_of_phandelver::CARD,
    &crate::tafr::dungeon_of_the_mad_mage::CARD,
    &crate::tafr::tomb_of_annihilation::CARD,
];

const RETURN_ONE: Effect = sequence(&[
    Effect::ChooseCards {
        player: you(),
        among: cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
        ),
        count: Amount::Fixed(1),
        limit: PickLimit::UpTo,
        prompt: Prompt::new(Purpose::Choose),
    },
    return_to_battlefield(those()),
]);

pub static CARD: CardDef = Printed::BarrowinOfClanUndurr
    .abilities(&[
        when_enters(&venture(you())),
        whenever_attacks(&if_then(
            Condition::CompletedDungeon(Players::You),
            &RETURN_ONE,
        )),
    ])
    .card()
    .creating(VENTURE);
