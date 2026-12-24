// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawl from the Cellar {B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. Put a +1/+1 counter on up to one
//! target Zombie you control.
//! Flashback {3}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 355e14634d93: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrawlFromTheCellar
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{B}"),
        parts: &[],
    }])
    .card();
