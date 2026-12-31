// Generated from the card store by `just card header`: notes go below the end marker.
//! Diluvian Primordial {5}{U}{U}
//! Creature — Avatar, 5/5
//!
//! Flying
//! When this creature enters, for each opponent, you may cast up to one target instant or sorcery
//! card from that player's graveyard without paying its mana cost. If a spell cast this way would
//! be put into a graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: CastTerms = CastTerms::FREE.exiled_instead();

pub static CARD: CardDef = Printed::DiluvianPrimordial
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::up_to_one(TargetKind::GraveyardCard, instant_or_sorcery())
                .for_each_opponent(),
        )
        // One card for each of the five opponents a six-player game has.
        .effect(&may_cast_up_to_on(you(), target(), &TERMS, 5))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRIMORDIAL: &str = Card::DiluvianPrimordial;
    const BOLT: &str = Card::LightningBolt;
    const ISLAND: &str = Card::Island;
    const SEVEN_ISLANDS: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("diluvian primordial casts an opponent's modal double faced sorcery")
            .interaction(&["Valakut Awakening"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Island"; 7])
            .hand(P0, &["Diluvian Primordial"])
            .library(P0, &["Island"; 20])
            .graveyard(P1, &["Valakut Awakening"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Diluvian Primordial"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: "Valakut Awakening",
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Valakut Awakening"),
                    count: 1,
                }),
            ]),
        Scenario::new(
            "Diluvian Primordial casts a card from the opponent's graveyard and exiles it",
        )
        .hand(P0, &[PRIMORDIAL])
        .battlefield(P0, SEVEN_ISLANDS)
        .graveyard(P1, &[BOLT])
        .interaction(&[BOLT])
        .actions(&[
            ME.casts(PRIMORDIAL),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Exile, BOLT, 1),
        ]),
    ];
}
