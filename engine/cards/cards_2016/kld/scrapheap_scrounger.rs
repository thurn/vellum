// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapheap Scrounger {2}
//! Artifact Creature — Construct, 3/2
//!
//! This creature can't block.
//! {1}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (unread 54563e0a619c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapheapScrounger
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::exile_other(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .card();
