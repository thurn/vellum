// Generated from the card store by `just card header`: notes go below the end marker.
//! Valduk, Keeper of the Flame {2}{R}
//! Legendary Creature — Human Shaman, 3/2
//!
//! At the beginning of combat on your turn, for each Aura and Equipment attached to Valduk, create
//! a 3/1 red Elemental creature token with trample and haste. Exile those tokens at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenR31
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

const ATTACHED: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::AttachedTo(&Objects::This),
])));

pub static CARD: CardDef = Printed::ValdukKeeperOfTheFlame
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens_arriving(you(), &ELEMENTAL, ATTACHED, Arrival::NONE),
                delay_with(1, those()),
            ]),
        ),
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer).next() })
            .effect(&exile(Objects::Carried)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VALDUK: &str = Card::ValdukKeeperOfTheFlame;
    const ELEMENTAL: &str = Token::ElementalTokenR31.name;
    const STRIKE: &str = Card::LightningStrike;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Valduk counts the Short Sword attached when they died")
            .interaction(&[Card::ShortSword, STRIKE])
            .battlefield(P0, &[VALDUK, Card::ShortSword, Card::Plains])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[STRIKE])
            .actions(&[
                ME.activates(Card::ShortSword, 1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(STRIKE),
                THEM.targets(VALDUK),
                Resolve,
                ME.has(Zone::Graveyard, VALDUK, 1),
                ME.controls(ELEMENTAL, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(ELEMENTAL, 0),
            ]),
        Scenario::new(
            "Valduk counts an opposing Aura and the token is exiled even if Valduk dies later",
        )
        .interaction(&[Card::Pacifism, STRIKE])
        .battlefield(
            P0,
            &[Card::Plains, Card::Plains, Card::Mountain, Card::Mountain],
        )
        .battlefield(P1, &[VALDUK])
        .hand(P0, &[Card::Pacifism, STRIKE])
        .library(P1, &[Card::Island; 4])
        .actions(&[
            ME.casts(Card::Pacifism),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            Resolve,
            THEM.controls(ELEMENTAL, 1),
            THEM.passes(),
            ME.casts(STRIKE),
            ME.targets(VALDUK),
            THEM.done_attacking(),
            THEM.has(Zone::Graveyard, VALDUK, 1),
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.controls(ELEMENTAL, 0),
        ]),
    ];
}
