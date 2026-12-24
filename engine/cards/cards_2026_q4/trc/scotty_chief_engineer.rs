// Generated from the card store by `just card header`: notes go below the end marker.
//! Scotty, Chief Engineer {3}{U}
//! Legendary Creature — Human Artificer, 3/4
//!
//! Tap an untapped artifact you control: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 6c356254706d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ScottyChiefEngineer
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(target()),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();
