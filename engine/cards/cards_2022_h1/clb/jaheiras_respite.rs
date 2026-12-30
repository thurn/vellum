// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaheira's Respite {4}{G}
//! Instant
//!
//! Search your library for up to X basic land cards, where X is the number of creatures attacking
//! you, put those cards onto the battlefield tapped, then shuffle.
//! Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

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

    const RESPITE: &str = Card::JaheirasRespite;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("two attackers find two basic lands and deal no combat damage")
                .battlefield(P0, &[Card::Forest; 5])
                .hand(P0, &[RESPITE])
                .library(P0, &[Card::Island, Card::Swamp, Card::Plains])
                .battlefield(P1, &[Prop::Vanilla; 2])
                .actions(&[
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.passes(),
                    ME.passes(),
                    ME.passes(),
                    THEM.attacks_with(Prop::Vanilla),
                    THEM.attacks_with(Prop::Vanilla),
                    ME.casts(RESPITE),
                    Resolve,
                    ME.picks_up_to(Card::Island),
                    ME.picks_up_to(Card::Swamp),
                    ME.tapped(Card::Island, 1),
                    ME.tapped(Card::Swamp, 1),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(20),
                ]),
        ];
}
