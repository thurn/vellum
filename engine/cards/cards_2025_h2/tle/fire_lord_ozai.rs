// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Lord Ozai {3}{B}
//! Legendary Creature — Human Noble, 4/4
//!
//! Whenever Fire Lord Ozai attacks, you may sacrifice another creature. If you do, add an amount of
//! {R} equal to the sacrificed creature's power. Until end of combat, you don't lose this mana as
//! steps end.
//! {6}: Exile the top card of each opponent's library. Until end of turn, you may play one of those
//! cards without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireLordOzai
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(you(), &sacrifice_another(you(), creature())),
            if_then(
                Condition::Did,
                &firebending_mana(Amount::Power(Objects::Sacrificed)),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{6}"))).effect(&sequence(&[
            exile(top_of_library(&Players::EachOpponent, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::FREE.played().once(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OZAI: &str = Card::FireLordOzai;
    const SPIRIT: &str = Prop::Flier;
    const BEARS: &str = Prop::GreenCreature;
    const MOUNTAIN: &str = Card::Mountain;
    const COMMANDERS: &[&str] = &[
        Card::AdelineResplendentCathar,
        Card::UrzaLordHighArtificer,
        Card::RekiTheHistoryOfKamigawa,
        Card::Griselbrand,
    ];

    const fn can_cast(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Exile,
            card,
            available,
        })
    }

    /// A four-seat game in which P0 has the mana for one activation and each opponent's top card
    /// is one that P0 could play: a creature, a land and another creature. The free creature in
    /// P0's hand gives them something else to do in their main phase.
    const POD: Scenario = Scenario::new("pod")
        .interaction(COMMANDERS)
        .seats(4)
        .format(GameFormat::Commander)
        .command_zone(P0, &[Card::AdelineResplendentCathar])
        .command_zone(P1, &[Card::UrzaLordHighArtificer])
        .command_zone(P2, &[Card::RekiTheHistoryOfKamigawa])
        .command_zone(P3, &[Card::Griselbrand])
        .battlefield(
            P0,
            &[
                OZAI, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[Prop::ColorlessCreature])
        .library(P1, &[BEARS, Card::Island])
        .library(P2, &[Card::Forest, Card::Island])
        .library(P3, &[SPIRIT, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The sacrificed creature's power is red mana until combat ends")
            .battlefield(P0, &[OZAI, SPIRIT])
            .actions(&[
                ME.attacks_with(OZAI),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, SPIRIT, 1),
                ME.mana(ManaColor::Red, 3),
                advance_to(1, TurnStep::CombatDamage),
                ME.mana(ManaColor::Red, 3),
                advance_to(1, TurnStep::PostcombatMain),
                ME.mana(ManaColor::Red, 0),
            ]),
        POD.titled("A countered free spell still uses up the one play among three exiled cards")
            .hand(P1, &[Prop::Instant])
            .battlefield(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(OZAI, 1),
                Resolve,
                can_cast(BEARS, true),
                can_cast(SPIRIT, true),
                ME.casts(BEARS),
                // Nobody can respond, so Counterspell resolves at once.
                THEM.casts(Prop::Instant),
                THEM.has(Zone::Graveyard, BEARS, 1),
                can_cast(SPIRIT, false),
                // Pass, or cast the card in hand: the exiled land can't be played either.
                ME.deciding(DecisionKind::Priority, 2),
                Player(P2).has(Zone::Exile, Card::Forest, 1),
                Player(P3).has(Zone::Exile, SPIRIT, 1),
            ]),
        Scenario::new("A cost increase is still paid for the free creature spell")
            .interaction(&[Card::SphereOfResistance])
            .battlefield(
                P0,
                &[
                    OZAI, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .battlefield(P1, &[Card::SphereOfResistance])
            .library(P1, &[BEARS, Card::Island])
            .actions(&[
                ME.activates(OZAI, 1),
                Resolve,
                ME.tapped(MOUNTAIN, 6),
                ME.casts(BEARS),
                ME.tapped(MOUNTAIN, 7),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        POD.titled("Playing the exiled land uses up the free play")
            .actions(&[
                ME.activates(OZAI, 1),
                Resolve,
                can_cast(BEARS, true),
                can_cast(SPIRIT, true),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
                can_cast(BEARS, false),
                can_cast(SPIRIT, false),
            ]),
    ];
}
