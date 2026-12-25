// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mouth of Sauron {3}{U}{B}
//! Legendary Creature — Human Advisor, 3/4
//!
//! When The Mouth of Sauron enters, target player mills three cards. Then amass Orcs X, where X is
//! the number of instant and sorcery cards in that player's graveyard. (Put X +1/+1 counters on an
//! Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army
//! creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPELLS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &target_player(),
    instant_or_sorcery(),
));

pub static CARD: CardDef = Printed::TheMouthOfSauron
    .abilities(&[when_enters(&sequence(&[
        mill(target_player(), 3),
        Effect::Amass {
            player: Players::You,
            army: crate::tokens::ORCS,
            count: SPELLS,
        },
    ]))
    .where_x()
    .target(&TargetSpec::player())])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
