// Generated from the card store by `just card header`: notes go below the end marker.
//! Bury in Books {4}{U}
//! Instant
//!
//! This spell costs {2} less to cast if it targets an attacking creature.
//! Put target creature into its owner's library second from the top.
// End of the generated card header.
// Provisional (unread ec726a888a5f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BuryInBooks
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&put_into_library(target(), LibraryPosition::FromTop(2))),
    ])
    .card();
