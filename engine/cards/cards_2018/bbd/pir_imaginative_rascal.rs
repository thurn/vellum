// Generated from the card store by `just card header`: notes go below the end marker.
//! Pir, Imaginative Rascal {2}{G}
//! Legendary Creature — Human, 1/1
//!
//! Partner with Toothy, Imaginary Friend (When this creature enters, target player may put Toothy
//! into their hand from their library, then shuffle.)
//! If one or more counters would be put on a permanent your team controls, that many plus one of
//! each of those kinds of counters are put on that permanent instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PirImaginativeRascal
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Toothy, Imaginary Friend")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Toothy, Imaginary Friend"),
        )),
        Ability::replacing(&Replacement::counters_put(
            &your_teams(),
            None,
            false,
            Rewrite::Plus(1),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Pir adds a loyalty counter as a planeswalker enters and to its plus cost",
    )
    .interaction(&[Card::TibaltTheFiendBlooded])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .permanents(
        P0,
        &[
            Permanent::new(Card::PirImaginativeRascal),
            Permanent::new(Card::TibaltTheFiendBlooded).counters(CounterKind::Loyalty, 3),
        ],
    )
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::TibaltTheFiendBlooded,
            kind: CounterKind::Loyalty,
            count: 3,
        }),
        Action::activate(P0, Card::TibaltTheFiendBlooded, 0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 20,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::TibaltTheFiendBlooded,
            kind: CounterKind::Loyalty,
            count: 5,
        }),
    ])];
}
