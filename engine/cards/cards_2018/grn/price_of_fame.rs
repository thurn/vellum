// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Fame {3}{B}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a legendary creature.
//! Destroy target creature.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread b47117c81874, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriceOfFame
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[destroy(target()), surveil(you(), 2)])),
    ])
    .card();
