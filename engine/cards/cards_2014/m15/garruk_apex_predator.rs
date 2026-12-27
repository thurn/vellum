// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Apex Predator {5}{B}{G}
//! Legendary Planeswalker — Garruk, loyalty 5
//!
//! +1: Destroy another target planeswalker.
//! +1: Create a 3/3 black Beast creature token with deathtouch.
//! −3: Destroy target creature. You gain life equal to its toughness.
//! −8: Target opponent gets an emblem with "Whenever a creature attacks you, it gets +5/+5 and
//! gains trample until end of turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Garruk, Apex Predator
use vellum_card::{SpecIx, Subject, TriggerEvent};
static BEAST: CardDef = Token::BeastTokenB.keywords(Keywords::DEATHTOUCH).card();

/// "Whenever a creature attacks you, it gets +5/+5 and gains trample until end of turn." An
/// attack on a planeswalker or a battle is no attack on you.
pub static EMBLEM: CardDef =
    card(
        "Garruk, Apex Predator Emblem",
        &[Face::EMPTY.abilities(&[
            Ability::triggered(
                &const {
                    Trigger::of(TriggerEvent::Attacks, Subject::A(creature()))
                        .attacking(Players::You)
                },
            )
            .effect(&modify(
                that_card(),
                &[
                    Modification::ModifyPt(5, 5),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
        ])],
    );

pub static CARD: CardDef = Printed::GarrukApexPredator
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::PLANESWALKER)).other(),
            )
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(Objects::Target(SpecIx::new(0))),
                },
            ])),
        Ability::activated(Cost::loyalty(-8))
            .target(&TargetSpec::opponent())
            .effect(&get_emblem(target_player(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&BEAST, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARRUK: &str = Card::GarrukApexPredator;
    const WALKER: &str = Prop::Planeswalker;
    const BEARS: &str = Card::GrizzlyBears;
    const GARGOYLE: &str = Card::DarksteelGargoyle;
    const APEX: Permanent = Permanent::new(GARRUK).counters(CounterKind::Loyalty, 5);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each of the two +1 abilities does its own thing")
            .permanents(P0, &[APEX])
            .battlefield(P1, &[WALKER])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(GARRUK, 0),
                Resolve,
                THEM.has(Zone::Graveyard, WALKER, 1),
                ME.has_loyalty(GARRUK, 6),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(GARRUK, 1),
                Resolve,
                ME.token_pt("Beast Token", 3, 3),
                ME.has_loyalty(GARRUK, 7),
            ]),
        Scenario::new("an indestructible creature stays and its toughness is gained")
            .interaction(&[GARGOYLE])
            .permanents(P0, &[APEX])
            .battlefield(P1, &[GARGOYLE])
            .actions(&[
                ME.activates(GARRUK, 2),
                Resolve,
                THEM.controls(GARGOYLE, 1),
                ME.life(23),
            ]),
        Scenario::new("the life is the toughness the creature last had")
            .interaction(&[Card::GiantGrowth])
            .permanents(P0, &[APEX])
            .battlefield(P1, &[BEARS, Card::Forest])
            .hand(P1, &[Card::GiantGrowth])
            .actions(&[
                ME.activates(GARRUK, 2),
                THEM.casts(Card::GiantGrowth),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.life(25),
            ]),
        Scenario::new("no life is gained when the target has left")
            .interaction(&[Card::Unsummon])
            .permanents(P0, &[APEX])
            .battlefield(P1, &[BEARS, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .actions(&[
                ME.activates(GARRUK, 2),
                THEM.casts(Card::Unsummon),
                Resolve,
                THEM.has(Zone::Hand, BEARS, 1),
                ME.life(20),
            ]),
    ];
}
