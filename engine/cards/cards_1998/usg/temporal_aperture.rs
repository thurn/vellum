// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Aperture {2}
//! Artifact
//!
//! {5}, {T}: Shuffle your library, then reveal the top card. Until end of turn, for as long as that
//! card remains on top of your library, play with the top card of your library revealed and you may
//! play that card without paying its mana cost. (If it has X in its mana cost, X is 0.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP_REVEALED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TemporalAperture
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&sequence(&[
            shuffle(you()),
            reveal(top_of_library(&you(), 1)),
            change_rule(&TOP_REVEALED, Duration::WhileTopOfLibrary),
            permit_cast(
                you(),
                those(),
                Duration::WhileTopOfLibrary,
                CastTerms::FREE.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const APERTURE: &str = Card::TemporalAperture;
    const TOME: &str = Card::JayemdaeTome;
    const BEARS: &str = Prop::GreenCreature;

    const fn castable_from_library(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Library,
            card,
            available,
        })
    }

    /// A library of one card, so that shuffling leaves that card on top.
    const APERTURE_AND_FIVE_LANDS: Scenario = Scenario::setup().battlefield(
        P0,
        &[
            APERTURE,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        APERTURE_AND_FIVE_LANDS
            .titled("Temporal Aperture casts the top card for free, with X as 0")
            .interaction(&[Card::Blaze])
            .library(P0, &[Card::Blaze])
            .actions(&[
                ME.activates(APERTURE, 0),
                Resolve,
                ME.casts(Card::Blaze),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Graveyard, Card::Blaze, 1),
            ]),
        APERTURE_AND_FIVE_LANDS
            .titled("Temporal Aperture lets the top card be played as a land")
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.activates(APERTURE, 0),
                Resolve,
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                ME.has_cards(Zone::Library, 0),
            ]),
        APERTURE_AND_FIVE_LANDS
            .titled("Temporal Aperture does nothing with an empty library")
            .library(P0, &[])
            .actions(&[
                ME.activates(APERTURE, 0),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Library, 0),
                ME.tapped(APERTURE, 1),
            ]),
        // The Rod of Ruin has the player stopped in the opponent's turn, when the instant is no
        // longer theirs to cast.
        Scenario::new("Temporal Aperture's permission ends with the turn")
            .interaction(&[Card::RodOfRuin, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    APERTURE,
                    Card::RodOfRuin,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::LightningBolt])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(APERTURE, 0),
                Resolve,
                castable_from_library(Card::LightningBolt, true),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                castable_from_library(Card::LightningBolt, false),
            ]),
        // Reclaim puts another card above the revealed one, and Jayemdae Tome draws that card,
        // so the revealed card is on top again with no permission left.
        Scenario::new("Temporal Aperture's permission ends when a card is put on top")
            .interaction(&[Card::Reclaim, TOME])
            .battlefield(
                P0,
                &[
                    APERTURE,
                    TOME,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Reclaim])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[BEARS])
            .actions(&[
                ME.activates(APERTURE, 0),
                Resolve,
                castable_from_library(BEARS, true),
                ME.casts(Card::Reclaim),
                Resolve,
                ME.library_top(&[Prop::Vanilla, BEARS]),
                castable_from_library(BEARS, false),
                ME.activates(TOME, 0),
                Resolve,
                ME.library_top(&[BEARS]),
                castable_from_library(BEARS, false),
            ]),
    ];
}
