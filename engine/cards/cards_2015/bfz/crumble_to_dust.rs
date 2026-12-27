// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumble to Dust {3}{R}
//! Sorcery
//!
//! Devoid (This card has no color.)
//! Exile target nonbasic land. Search its controller's graveyard, hand, and library for any number
//! of cards with the same name as that land and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_LAND: Objects = target();

const NONBASIC_LAND: Filter =
    Filter::All(&[Filter::Not(&Filter::Supertypes(Supertypes::BASIC)), land()]);

pub static CARD: CardDef = Printed::CrumbleToDust
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(NONBASIC_LAND))
        .effect(&sequence(&[
            exile(THAT_LAND),
            search_zones(
                you(),
                &Players::ControllerOf(THAT_LAND),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&THAT_LAND),
                Found::Exile,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRUMBLE: &str = Card::CrumbleToDust;
    const NONBASIC: &str = Prop::NonbasicLand;

    const fn crumbling(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[CRUMBLE])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[NONBASIC])
            .graveyard(P1, &[NONBASIC])
            .hand(P1, &[NONBASIC])
            .library(P1, &[NONBASIC, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        crumbling("Crumble to Dust exiles copies across graveyard, hand, and library").actions(&[
            ME.casts(CRUMBLE),
            Resolve,
            ME.picks_up_to(NONBASIC),
            ME.picks_up_to(NONBASIC),
            ME.picks_up_to(NONBASIC),
            THEM.has(Zone::Exile, NONBASIC, 4),
            THEM.has(Zone::Graveyard, NONBASIC, 0),
            THEM.has(Zone::Hand, NONBASIC, 0),
            THEM.has(Zone::Library, NONBASIC, 0),
        ]),
        crumbling("Crumble to Dust may leave copies in those zones").actions(&[
            ME.casts(CRUMBLE),
            Resolve,
            ME.done_picking(),
            THEM.has(Zone::Exile, NONBASIC, 1),
            THEM.has(Zone::Graveyard, NONBASIC, 1),
            THEM.has(Zone::Hand, NONBASIC, 1),
            THEM.has(Zone::Library, NONBASIC, 1),
        ]),
    ];
}
