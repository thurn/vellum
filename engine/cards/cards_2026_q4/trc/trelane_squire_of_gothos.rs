// Generated from the card store by `just card header`: notes go below the end marker.
//! Trelane, Squire of Gothos {5}{U}
//! Legendary Creature — Q, 4/5
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Trelane can't be blocked.
// End of the generated card header.
// Provisional (unread 122c8ac27871, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrelaneSquireOfGothos
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
