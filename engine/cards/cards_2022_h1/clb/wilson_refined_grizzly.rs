// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilson, Refined Grizzly {1}{G}
//! Legendary Creature — Bear Warrior, 2/2
//!
//! This spell can't be countered.
//! Reach, vigilance, trample
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (unread 6367d95047a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WilsonRefinedGrizzly
    .keywords(
        Keywords::REACH
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
