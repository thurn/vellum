// Generated from the card store by `just card header`: notes go below the end marker.
//! Frankenstein's Monster {X}{B}{B}
//! Creature — Zombie, 0/1
//!
//! As this creature enters, exile X creature cards from your graveyard. If you can't, put this
//! creature into its owner's graveyard instead of onto the battlefield. For each creature card
//! exiled this way, this creature enters with a +2/+0, +1/+1, or +0/+2 counter on it.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrankensteinsMonster
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(
            &CostPart::exile_x_from_graveyard(creature()),
        )),
        Ability::replacing(&Replacement::enters_with_chosen_counters(
            &[
                CounterKind::PlusTwoPlusZero,
                CounterKind::PlusOne,
                CounterKind::PlusZeroPlusTwo,
            ],
            &Amount::X,
        ))
        .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MONSTER: &str = Card::FrankensteinsMonster;
    const BEARS: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;
    const SWAMPS_4: &[&str] = &[Card::Swamp; 4];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two of three creature cards are exiled, for a counter of two kinds")
            .battlefield(P0, SWAMPS_4)
            .hand(P0, &[MONSTER])
            .graveyard(P0, &[BEARS, FLIER, Prop::Vanilla])
            .actions(&[
                ME.casts(MONSTER),
                ME.x(2),
                Resolve,
                ME.picks(BEARS),
                ME.picks(FLIER),
                ME.chooses_counter(CounterKind::PlusTwoPlusZero),
                ME.chooses_counter(CounterKind::PlusZeroPlusTwo),
                ME.has(Zone::Exile, BEARS, 1),
                ME.has(Zone::Exile, FLIER, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.pt(MONSTER, 2, 3),
            ]),
        Scenario::new("one kind of counter may be chosen for every card exiled")
            .battlefield(P0, SWAMPS_4)
            .hand(P0, &[MONSTER])
            .graveyard(P0, &[BEARS, FLIER])
            .actions(&[
                ME.casts(MONSTER),
                ME.x(2),
                Resolve,
                ME.picks(BEARS),
                ME.chooses_counter(CounterKind::PlusOne),
                ME.chooses_counter(CounterKind::PlusOne),
                ME.counters(MONSTER, CounterKind::PlusOne, 2),
                ME.pt(MONSTER, 2, 3),
            ]),
        Scenario::new("with too few creature cards it goes to the graveyard and exiles none")
            .battlefield(P0, SWAMPS_4)
            .hand(P0, &[MONSTER])
            .graveyard(P0, &[BEARS, Prop::Instant])
            .graveyard(P1, &[FLIER])
            .actions(&[
                ME.casts(MONSTER),
                ME.x(2),
                Resolve,
                ME.has(Zone::Graveyard, MONSTER, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                THEM.has(Zone::Graveyard, FLIER, 1),
            ]),
        Scenario::new("returned from the graveyard its X is 0, so it exiles nothing and enters")
            .interaction(&[Card::Zombify])
            .battlefield(P0, SWAMPS_4)
            .hand(P0, &[Card::Zombify])
            .graveyard(P0, &[MONSTER, BEARS])
            .actions(&[
                ME.casts(Card::Zombify),
                ME.targets(MONSTER),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.pt(MONSTER, 0, 1),
            ]),
    ];
}
