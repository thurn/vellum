// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrill-Kill Disciple {2}{R}
//! Creature — Human Mercenary, 3/2
//!
//! Squad—{1}, Discard a card. (As an additional cost to cast this spell, you may pay its squad cost
//! any number of times. When this creature enters, create that many tokens that are copies of it.)
//! When this creature dies, create a Junk token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

static SQUAD_COST: Cost = Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]);

pub static CARD: CardDef = Printed::ThrillKillDisciple
    .casting(&[CastingOption::squad_cost(&SQUAD_COST)])
    .abilities(&[
        Ability::SQUAD,
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &JUNK, 1)),
    ])
    .card()
    .creating(&[&JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::JUNK_TOKEN;

    const DISCIPLE: &str = Card::ThrillKillDisciple;

    pub const SCENARIOS: &[Scenario] = &[
        // Paying squad zero times makes no copies; dying creates one Junk token.
        Scenario::new(
            "Thrill-Kill Disciple with squad zero makes one creature and a Junk on death",
        )
        .interaction(&[Card::LightningBolt])
        .battlefield(P0, &[Card::Mountain; 4])
        .battlefield(P1, &[Card::Mountain])
        .hand(P0, &[DISCIPLE, Card::Mountain])
        .hand(P1, &[Card::LightningBolt])
        .actions(&[
            ME.casts(DISCIPLE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.controls(DISCIPLE, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(DISCIPLE),
            Resolve,
            ME.controls(DISCIPLE, 0),
            ME.controls(JUNK_TOKEN, 1),
        ]),
        // Paying squad once discards one card and pays {1} extra to make one copy.
        Scenario::new("Thrill-Kill Disciple with squad one discards a card and makes a copy")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[DISCIPLE, Card::Island])
            .actions(&[
                ME.casts(DISCIPLE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                Resolve,
                ME.controls(DISCIPLE, 2),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.tapped(Card::Mountain, 4),
            ]),
        // Paying squad twice discards two distinct cards and creates two copies simultaneously.
        Scenario::new(
            "Thrill-Kill Disciple with squad two discards two cards and makes two copies",
        )
        .battlefield(P0, &[Card::Mountain; 5])
        .hand(P0, &[DISCIPLE, Card::Island, Card::Swamp])
        .actions(&[
            ME.casts(DISCIPLE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.picks(Card::Island),
            Resolve,
            Resolve,
            ME.controls(DISCIPLE, 3),
            ME.has(Zone::Graveyard, Card::Island, 1),
            ME.has(Zone::Graveyard, Card::Swamp, 1),
            ME.tapped(Card::Mountain, 5),
        ]),
        // Original killed before squad resolves: original makes a Junk, squad still creates the
        // copy, and killing that copy later also creates a Junk token.
        Scenario::new("Thrill-Kill Disciple copy creates Junk when it dies after original left")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[Card::Mountain; 2])
            .hand(P0, &[DISCIPLE, Card::Island])
            .hand(P1, &[Card::LightningBolt, Card::LightningBolt])
            .actions(&[
                ME.casts(DISCIPLE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(DISCIPLE),
                Resolve,
                Resolve,
                ME.controls(JUNK_TOKEN, 1),
                Resolve,
                ME.controls(DISCIPLE, 1),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(DISCIPLE),
                Resolve,
                ME.controls(DISCIPLE, 0),
                ME.controls(JUNK_TOKEN, 2),
            ]),
    ];
}
