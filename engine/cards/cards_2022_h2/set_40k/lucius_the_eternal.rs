// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucius the Eternal {3}{B}{R}
//! Legendary Creature — Astartes Warrior, 5/3
//!
//! Haste
//! Armour of Shrieking Souls — When Lucius the Eternal dies, exile it and choose target creature an
//! opponent controls. When that creature leaves the battlefield, return this card from exile to the
//! battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::LuciusTheEternal
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ))
            .effect(&sequence(&[
                exile_linked(Objects::TriggeredOnIn(Zone::Graveyard)),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Leaves, Subject::Carried(Filter::Any)).next(),
        )
        .effect(&return_to_battlefield(exiled_with_this())),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
    ])
    .flavor_words(&[FlavorWord::new(0, "Armour of Shrieking Souls")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A destroyed Lucius is exiled and returns when the creature that was chosen leaves",
    )
    .interaction(&[Card::GoForTheThroat, Card::Unsummon, Card::UndergroundSea])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(
        P0,
        &[
            Card::LuciusTheEternal,
            Card::UndergroundSea,
            Card::UndergroundSea,
            Card::UndergroundSea,
        ],
    )
    .hand(P0, &[Card::GoForTheThroat, Card::Unsummon])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::GrizzlyBears])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::GoForTheThroat),
        Action::choose(P0, DecisionKind::Target, Card::LuciusTheEternal),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some(Card::LuciusTheEternal),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: Some(Card::LuciusTheEternal),
            count: 0,
        }),
        Action::cast(P0, Card::Unsummon),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::LuciusTheEternal,
            count: 1,
        }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: None,
            count: 2,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::LuciusTheEternal,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(Card::GrizzlyBears),
            count: 1,
        }),
    ])];
}
