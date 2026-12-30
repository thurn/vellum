// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fourth Doctor {2}{G}{U}
//! Legendary Creature — Time Lord Doctor, 4/4
//!
//! You may look at the top card of your library any time.
//! Would You Like A...? — Once each turn, you may play a historic land or cast a historic spell
//! from the top of your library. When you do, create a Food token. (Artifacts, legendaries, and
//! Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TheFourthDoctor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromLibraryTopOnceEachTurn {
                cards: Filter::Historic,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::plays_this_way(Players::You, Filter::Any))
            .effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .flavor_words(&[FlavorWord::new(1, "Would You Like A...?")])
    .card()
    .creating(&[&FOOD]);
