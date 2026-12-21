// Generated from the card store by `just card header`: notes go below the end marker.
//! Adorned Pouncer {1}{W}
//! Creature — Cat, 1/1
//!
//! Double strike
//! Eternalize {3}{W}{W} ({3}{W}{W}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Cat with no mana cost. Eternalize only as a sorcery.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdornedPouncer
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::eternalize(mana("{3}{W}{W}"), 0)])
    .excepts(&[ETERNALIZED])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POUNCER: &str = Card::AdornedPouncer;

    pub const SCENARIOS: &[Scenario] = &[
        // After Adorned Pouncer dies during its owner's main phase, the active player gets
        // priority first and can activate eternalize before an opponent can exile it with Surgical
        // Extraction; exiling the card is part of the cost, so Surgical Extraction cannot target
        // it in response either.
        Scenario::new(
            "Active player can eternalize Adorned Pouncer before Surgical Extraction exiles it",
        )
        .interaction(&[Card::SurgicalExtraction, Card::LightningBolt])
        .battlefield(
            P0,
            &[
                POUNCER,
                Card::Mountain,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .hand(P0, &[Card::LightningBolt])
        .hand(P1, &[Card::SurgicalExtraction])
        .actions(&[
            ME.casts(Card::LightningBolt),
            ME.targets(POUNCER),
            Resolve,
            ME.activates(POUNCER, 0),
            Resolve,
            ME.has(Zone::Exile, POUNCER, 1),
            ME.has(Zone::Graveyard, POUNCER, 0),
            THEM.has(Zone::Hand, Card::SurgicalExtraction, 1),
            ME.controls(POUNCER, 1),
            ME.token_pt(POUNCER, 4, 4),
        ]),
        // The eternalized token copies the printed card modified by eternalize (not counters the
        // creature had before it died), and has no mana cost (mana value 0), so Prismatic Ending
        // cast for X=0 with {W} can exile it.
        Scenario::new("Eternalized Adorned Pouncer does not copy counters it had before dying")
            .interaction(&[Card::LightningBolt, Card::PrismaticEnding])
            .permanents(
                P0,
                &[
                    Permanent::new(POUNCER).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                ],
            )
            .battlefield(P1, &[Card::Mountain, Card::Plains])
            .hand(P1, &[Card::LightningBolt, Card::PrismaticEnding])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets(POUNCER),
                ME.activates(POUNCER, 0),
                Resolve,
                ME.controls(POUNCER, 1),
                ME.token_pt(POUNCER, 4, 4),
                ME.counters(POUNCER, CounterKind::PlusOne, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::PrismaticEnding),
                THEM.x(0),
                ME.controls(POUNCER, 0),
            ]),
        // Eternalize's modifications (4/4, black, Zombie in addition to Cat, no mana cost) are
        // copiable values: Phantasmal Image copying the token keeps them all.
        Scenario::new(
            "A copy of an eternalized Adorned Pouncer is a 4/4 black Zombie Cat with mana value 0",
        )
        .interaction(&[Card::PhantasmalImage])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Island,
                Card::Island,
            ],
        )
        .graveyard(P0, &[POUNCER])
        .hand(P0, &[Card::PhantasmalImage])
        .actions(&[
            ME.activates(POUNCER, 0),
            Resolve,
            ME.token_pt(POUNCER, 4, 4),
            ME.colored(Zone::Battlefield, POUNCER, Colors::BLACK),
            ME.has_subtype(POUNCER, Subtype::Zombie, true),
            ME.has_subtype(POUNCER, Subtype::Cat, true),
            ME.casts(Card::PhantasmalImage),
            Resolve,
            ME.picks_up_to(POUNCER),
            ME.controls(POUNCER, 2),
            ME.pt(POUNCER, 4, 4),
            ME.colored(Zone::Battlefield, POUNCER, Colors::BLACK),
            ME.has_subtype(POUNCER, Subtype::Zombie, true),
            ME.has_subtype(POUNCER, Subtype::Cat, true),
            ME.has_subtype(POUNCER, Subtype::Illusion, true),
        ]),
    ];
}
