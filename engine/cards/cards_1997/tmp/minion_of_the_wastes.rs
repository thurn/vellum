// Generated from the card store by `just card header`: notes go below the end marker.
//! Minion of the Wastes {3}{B}{B}{B}
//! Creature — Minion, */*
//!
//! Trample
//! As this creature enters, pay any amount of life.
//! Minion of the Wastes's power and toughness are each equal to the life paid as it entered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The life paid as this creature entered.
const PAID: Amount = Amount::Paid(PaidAmount::EntryLifePaid(this()));

pub static CARD: CardDef = Printed::MinionOfTheWastes
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::pay_life_as_enters()),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&PAID, &PAID)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MINION: &str = Card::MinionOfTheWastes;

    const fn casting(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Swamp; 6])
            .hand(P0, &[MINION])
    }

    pub const SCENARIOS: &[Scenario] = &[
        casting("Minion of the Wastes is as large as the life paid for it").actions(&[
            ME.casts(MINION),
            Resolve,
            ME.chooses_number(5),
            ME.life(15),
            ME.pt(MINION, 5, 5),
        ]),
        casting("Minion of the Wastes with no life paid dies").actions(&[
            ME.casts(MINION),
            Resolve,
            ME.chooses_number(0),
            ME.life(20),
            ME.has(Zone::Graveyard, MINION, 1),
        ]),
        // It pays all 3 of its controller's life, who then loses (see CR 704.5a).
        casting("Minion of the Wastes can take all the life its controller has")
            .life(P0, 3)
            .actions(&[
                ME.casts(MINION),
                Resolve,
                ME.deciding(DecisionKind::Mode, 4),
                ME.chooses_number(3),
                wins(THEM),
            ]),
        // The number belongs to the permanent, not to who controls it (see CR 607.2g).
        casting("Minion of the Wastes keeps its size under another player")
            .interaction(&[Card::ActOfTreason])
            .battlefield(P1, &[Card::Mountain; 3])
            .hand(P1, &[Card::ActOfTreason])
            .library(P0, &[Card::Swamp])
            .library(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(MINION),
                Resolve,
                ME.chooses_number(4),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ActOfTreason),
                Resolve,
                THEM.pt(MINION, 4, 4),
            ]),
        // No life was paid for the creature that becomes a copy, so it is 0/0.
        casting("a creature that becomes a copy of Minion of the Wastes paid no life")
            .interaction(&[Card::Cytoshape])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[MINION, Card::Cytoshape])
            .actions(&[
                ME.casts(MINION),
                Resolve,
                ME.chooses_number(4),
                ME.casts(Card::Cytoshape),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.picks(MINION),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.pt(MINION, 4, 4),
            ]),
    ];
}
