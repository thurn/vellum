// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaheira's Respite {4}{G}
//! Instant
//!
//! Search your library for up to X basic land cards, where X is the number of creatures attacking
//! you, put those cards onto the battlefield tapped, then shuffle.
//! Prevent all combat damage that would be dealt this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaheirasRespite
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AttackingPlayer(&Players::You),
            ]))),
            found: Found::OntoBattlefieldTapped,
        },
        prevent_damage(
            Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            ),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
