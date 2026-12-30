// Generated from the card store by `just card header`: notes go below the end marker.
//! Wave of Vitriol {5}{G}{G}
//! Sorcery
//!
//! Each player sacrifices all artifacts, enchantments, and nonbasic lands they control. For each
//! land sacrificed this way, its controller may search their library for a basic land card and put
//! it onto the battlefield tapped. Then each player who searched their library this way shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND: Filter = Filter::Types(Types::LAND);
const NONBASIC: Filter = Filter::Not(&Filter::Supertypes(Supertypes::BASIC));

pub static CARD: CardDef = Printed::WaveOfVitriol
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
            Filter::All(&[NONBASIC, LAND]),
        ]))),
        for_each_player(
            each_player(),
            &may(
                that_player(),
                &Effect::Search {
                    player: that_player(),
                    filter: Filter::All(&[LAND, Filter::Supertypes(Supertypes::BASIC)]),
                    count: Amount::SacrificedMatching(&Filter::All(&[
                        LAND,
                        Filter::Whose(&Players::ThatPlayer),
                    ])),
                    found: Found::OntoBattlefieldTapped,
                },
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAVE: &str = Card::WaveOfVitriol;
    const DUAL: &str = Prop::NonbasicLand;
    /// The third player.
    const OTHER: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each player finds a basic land for each nonbasic land they lost")
            // The land in hand keeps the game waiting for its player after the spell.
            .hand(P0, &[WAVE, Card::Forest])
            .battlefield(P0, &[Card::Forest; 7])
            .permanents(P0, &[Permanent::new(DUAL)])
            .battlefield(
                P1,
                &[DUAL, DUAL, Card::Island, Prop::Equipment, Prop::Flier],
            )
            .library(P0, &[Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Plains, Card::Plains, Card::Plains, DUAL])
            .actions(&[
                ME.casts(WAVE),
                Resolve,
                ME.yes(),
                ME.picks_up_to(Card::Swamp),
                // Nothing enters until every player has searched.
                ME.controls(Card::Swamp, 0),
                THEM.yes(),
                THEM.picks_up_to(Card::Plains),
                THEM.picks_up_to(Card::Plains),
                ME.controls(Card::Swamp, 1),
                ME.tapped(Card::Swamp, 1),
                THEM.controls(Card::Plains, 2),
                THEM.tapped(Card::Plains, 2),
                THEM.controls(DUAL, 0),
                THEM.controls(Card::Island, 1),
                THEM.controls(Prop::Flier, 1),
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
            ]),
        Scenario::new("a player who lost no land is not asked, and one may decline")
            .seats(3)
            .hand(P0, &[WAVE, Card::Forest])
            .battlefield(P0, &[Card::Forest; 7])
            .battlefield(P1, &[Prop::Equipment])
            .battlefield(P2, &[DUAL])
            .library(P2, &[Card::Plains])
            .actions(&[
                ME.casts(WAVE),
                Resolve,
                OTHER.no(),
                OTHER.controls(Card::Plains, 0),
                OTHER.has(Zone::Graveyard, DUAL, 1),
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
            ]),
    ];
}
