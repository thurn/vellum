// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Artist {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! This creature can't be blocked.
//! {U}, Discard a card: Return this creature to its owner's hand.
// End of the generated card header.
// Phase draft 833cdd220be6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
