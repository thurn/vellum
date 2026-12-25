// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Tunnel
//! Land
//!
//! {T}, Sacrifice this land: Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
//! {T}, Sacrifice this land: Target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 02d41ac25e8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeTunnel
    .abilities(&[
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
