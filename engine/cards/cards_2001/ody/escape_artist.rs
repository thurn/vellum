// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Artist {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! This creature can't be blocked.
//! {U}, Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 833cdd220be6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeArtist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(this())),
    ])
    .card();
