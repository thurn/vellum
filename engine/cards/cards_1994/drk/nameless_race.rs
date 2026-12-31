// Generated from the card store by `just card header`: notes go below the end marker.
//! Nameless Race {3}{B}
//! Creature, */*
//!
//! Trample
//! As this creature enters, pay any amount of life. The amount you pay can't be more than the total
//! number of white nontoken permanents your opponents control plus the total number of white cards
//! in their graveyards.
//! Nameless Race's power and toughness are each equal to the life paid as it entered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHITE: Filter = Filter::Colors(Colors::WHITE);

/// "The total number of white nontoken permanents your opponents control plus the total number of
/// white cards in their graveyards."
const MOST: Amount = Amount::Sum(
    &Amount::Count(&permanents_controlled_by(
        &Players::EachOpponent,
        Filter::All(&[WHITE, nontoken()]),
    )),
    &Amount::Count(&cards_in(Zone::Graveyard, &Players::EachOpponent, WHITE)),
);

/// The life paid as this creature entered.
const PAID: Amount = Amount::Paid(PaidAmount::EntryLifePaid(this()));

pub static CARD: CardDef = Printed::NamelessRace
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::pay_life_as_enters_up_to(&MOST)),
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

    const RACE: &str = Card::NamelessRace;
    const WHITE: &str = Prop::GreenWhiteCreature;

    const fn casting(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[RACE])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // P0's own white card doesn't count, nor does P1's creature that isn't white.
        casting("no more life is paid than the opponent has white permanents and cards")
            .graveyard(P0, &[WHITE])
            .battlefield(P1, &[WHITE, Prop::Vanilla])
            .graveyard(P1, &[WHITE])
            .actions(&[
                ME.casts(RACE),
                Resolve,
                ME.deciding(DecisionKind::Mode, 3),
                ME.chooses_number(2),
                ME.life(18),
                ME.pt(RACE, 2, 2),
            ]),
        casting("less than the most may be paid")
            .graveyard(P1, &[WHITE, WHITE, WHITE])
            .actions(&[
                ME.casts(RACE),
                Resolve,
                ME.chooses_number(1),
                ME.life(19),
                ME.pt(RACE, 1, 1),
            ]),
        casting("Nameless Race is 0/0 and dies while no opponent has anything white")
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(RACE),
                Resolve,
                ME.life(20),
                ME.has(Zone::Graveyard, RACE, 1),
            ]),
        // The payment can't be more than the player's life either.
        casting("a player with 1 life can pay 1 at most")
            .life(P0, 1)
            .graveyard(P1, &[WHITE, WHITE, WHITE])
            .actions(&[
                ME.casts(RACE),
                Resolve,
                ME.deciding(DecisionKind::Mode, 2),
                ME.chooses_number(0),
                ME.life(1),
                ME.has(Zone::Graveyard, RACE, 1),
            ]),
        casting("what all opponents have counts together")
            .seats(3)
            .battlefield(P1, &[WHITE])
            .graveyard(P2, &[WHITE, WHITE])
            .actions(&[
                ME.casts(RACE),
                Resolve,
                ME.deciding(DecisionKind::Mode, 4),
                ME.chooses_number(3),
                ME.life(17),
                ME.pt(RACE, 3, 3),
            ]),
    ];
}
