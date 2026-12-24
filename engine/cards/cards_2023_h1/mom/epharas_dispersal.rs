// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephara's Dispersal {2}{U}
//! Instant
//!
//! This spell costs {2} less to cast if it targets an attacking creature.
//! Return target creature to its owner's hand. Surveil 2. (Look at the top two cards of your
//! library, then put any number of them into your graveyard and the rest on top of your library in
//! any order.)
// End of the generated card header.
// Provisional (unread a310bda2a5fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpharasDispersal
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
            .effect(&sequence(&[return_to_hand(target()), surveil(you(), 2)])),
    ])
    .card();
