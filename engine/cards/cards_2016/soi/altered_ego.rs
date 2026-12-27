// Generated from the card store by `just card header`: notes go below the end marker.
//! Altered Ego {X}{2}{G}{U}
//! Creature — Shapeshifter, 0/0
//!
//! This spell can't be countered.
//! You may have this creature enter as a copy of any creature on the battlefield, except it enters
//! with X additional +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlteredEgo
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::replacing(&Replacement::enter_as_copy_with_counters(
            &Filter::Types(Types::CREATURE),
            CounterKind::PlusOne,
            &Amount::X,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EGO: &str = Card::AlteredEgo;
    const ENDLESS: &str = Card::EndlessOne;
    const BEAR: &str = Card::WalkingCorpse;
    const GARGANTUAN: &str = Card::QuicksilverGargantuan;
    const SHOCK: &str = Card::Shock;
    const GHOUL: &str = Card::DiregrafGhoul;
    const SCALES: &str = Card::HardenedScales;
    const REANIMATE: &str = Card::Reanimate;
    const COUNTERSPELL: &str = Card::Counterspell;

    const LANDS: &[&str] = &[
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The copied card's X is 0, so it gets only Altered Ego's counters.
        Scenario::new("Altered Ego copies an opponent's creature with X more counters")
            .interaction(&[ENDLESS])
            .hand(P0, &[EGO])
            .battlefield(P0, LANDS)
            .permanents(
                P1,
                &[Permanent::new(ENDLESS).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.casts(EGO),
                ME.x(2),
                Resolve,
                ME.picks_up_to(ENDLESS),
                ME.counters(ENDLESS, CounterKind::PlusOne, 2),
                ME.pt(ENDLESS, 2, 2),
            ]),
        Scenario::new("Altered Ego with X of 0 is only the copy")
            .interaction(&[BEAR])
            .hand(P0, &[EGO])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.casts(EGO),
                ME.x(0),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.controls(BEAR, 1),
                ME.counters(BEAR, CounterKind::PlusOne, 0),
                ME.pt(BEAR, 2, 2),
            ]),
        Scenario::new("Altered Ego that copies nothing gets no counters and dies")
            .interaction(&[BEAR])
            .hand(P0, &[EGO])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.casts(EGO),
                ME.x(2),
                Resolve,
                ME.done_picking(),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
        // It enters tapped as the Ghoul does, and Hardened Scales adds to its X counters.
        Scenario::new("Altered Ego keeps the copy's entry and takes other counter changes")
            .interaction(&[GHOUL, SCALES])
            .hand(P0, &[EGO])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    SCALES,
                ],
            )
            .battlefield(P1, &[GHOUL])
            .actions(&[
                ME.casts(EGO),
                ME.x(2),
                Resolve,
                ME.picks_up_to(GHOUL),
                ME.tapped(GHOUL, 1),
                ME.counters(GHOUL, CounterKind::PlusOne, 3),
                ME.pt(GHOUL, 5, 5),
            ]),
        // The second copy takes the first one's counters and X with it.
        Scenario::new("Altered Ego copying a copier gives the next creature an X of 0")
            .interaction(&[GARGANTUAN, ENDLESS, SHOCK])
            .hand(P0, &[EGO, SHOCK])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                ],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(ENDLESS).counters(CounterKind::PlusOne, 1),
                    Permanent::new(GARGANTUAN),
                ],
            )
            .actions(&[
                ME.casts(EGO),
                ME.x(2),
                Resolve,
                ME.picks_up_to(GARGANTUAN),
                ME.picks_up_to(ENDLESS),
                // The original dies, which leaves the copy to read.
                ME.casts(SHOCK),
                ME.targets(ENDLESS),
                Resolve,
                ME.counters(ENDLESS, CounterKind::PlusOne, 0),
                ME.pt(ENDLESS, 7, 7),
            ]),
        Scenario::new("Altered Ego put onto the battlefield has an X of 0")
            .interaction(&[BEAR, REANIMATE])
            .hand(P0, &[REANIMATE])
            .graveyard(P0, &[EGO])
            .battlefield(P0, &[Card::Swamp])
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.casts(REANIMATE),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.controls(BEAR, 1),
                ME.counters(BEAR, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Altered Ego can't be countered")
            .interaction(&[BEAR])
            .hand(P0, &[EGO])
            .hand(P1, &[COUNTERSPELL])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Card::Island, Card::Island, BEAR])
            .actions(&[
                ME.casts(EGO),
                ME.x(1),
                THEM.casts(COUNTERSPELL),
                Resolve,
                ME.picks_up_to(BEAR),
                ME.counters(BEAR, CounterKind::PlusOne, 1),
            ]),
    ];
}
