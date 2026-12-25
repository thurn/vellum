// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Ghost, Intangible Genius {2}{U}{R}
//! Legendary Creature — Human Scientist Villain, 2/3
//!
//! Ward {2}
//! Red Ghost can't be blocked.
//! Whenever you draw your second card each turn, create a 3/3 red Ape Villain creature token with
//! haste.
// End of the generated card header.
// Provisional (unread e2b1f475b512, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Red Ghost, Intangible Genius
static APE_VILLAIN: CardDef = Token::ApeVillainToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef =
    Printed::RedGhostIntangibleGenius
        .abilities(&[
            Ability::ward(Cost::mana(mana("{2}"))),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &APE_VILLAIN, 1)),
        ])
        .card()
        .creating(&[&APE_VILLAIN]);
