// Generated from the card store by `just card header`: notes go below the end marker.
//! Ormos, Archive Keeper {4}{U}{U}
//! Legendary Creature — Sphinx, 5/5
//!
//! Flying
//! If you would draw a card while your library has no cards in it, instead put five +1/+1 counters
//! on Ormos.
//! {1}{U}{U}, Discard three cards with different names: Draw five cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIBRARY_IS_EMPTY: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Library,
        filter: yours(),
    }),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::OrmosArchiveKeeper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You))
            .only_if(&LIBRARY_IS_EMPTY)
            .effect(&add_counters(this(), CounterKind::PlusOne, 5)),
        Ability::activated(Cost::of(
            mana("{1}{U}{U}"),
            &[CostPart::discard_different_names(Filter::Any, 3)],
        ))
        .effect(&draw(you(), 5)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORMOS: &str = Card::OrmosArchiveKeeper;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const ELVES: &str = Prop::Vanilla;
    const DRAKE: &str = Card::WindDrake;
    const DRAW_TWO: &str = Card::Divination;
    const ISLANDS: &[&str] = &[Card::Island; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ormos discards three cards with different names to draw five")
            .battlefield(P0, &[ORMOS, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[BEARS, BEARS, GIANT, ELVES, DRAKE])
            .library(P0, ISLANDS)
            .actions(&[
                ME.activates(ORMOS, 1),
                ME.picks(BEARS),
                ME.picks(GIANT),
                ME.picks(ELVES),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Hand, DRAKE, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Hand, Card::Island, 5),
            ]),
        // The library holds one card: it is drawn, and each of the three draws after it is
        // replaced, so Ormos attacks with a power of 20.
        Scenario::new("Each draw from an empty library puts five counters on Ormos")
            .interaction(&[DRAW_TWO])
            .battlefield(
                P0,
                &[
                    ORMOS,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[DRAW_TWO, DRAW_TWO])
            .library(P0, &[BEARS])
            .actions(&[
                ME.casts(DRAW_TWO),
                Resolve,
                ME.casts(DRAW_TWO),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ORMOS),
                wins(ME),
            ]),
    ];
}
