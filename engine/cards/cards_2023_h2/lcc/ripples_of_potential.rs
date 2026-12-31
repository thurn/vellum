// Generated from the card store by `just card header`: notes go below the end marker.
//! Ripples of Potential {1}{U}
//! Instant
//!
//! Proliferate, then choose any number of permanents you control that had a counter put on them
//! this way. Those permanents phase out. (To proliferate, choose any number of permanents and/or
//! players, then give each another counter of each kind already there. Treat phased-out permanents
//! and anything attached to them as though they don't exist until their controller's next turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipplesOfPotential
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Proliferate,
        // `those()` is the permanents that got a counter.
        choose_any_number(
            you(),
            Objects::Matching(&those(), yours()),
            Prompt::new(Purpose::Choose),
        ),
        phase_out(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIPPLES: &str = Card::RipplesOfPotential;
    const MINE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::GreenCreature;
    const THEIRS: &str = Prop::Flier;
    const VORINCLEX: &str = Card::VorinclexMonstrousRaider;

    pub const SCENARIOS: &[Scenario] = &[
        // A creature of another player's that got a counter is not among "permanents you control".
        Scenario::new("Ripples of Potential phases out only the permanents of yours you choose")
            .seats(3)
            .permanents(
                P0,
                &[
                    Permanent::new(MINE).counters(CounterKind::PlusOne, 1),
                    Permanent::new(OTHER).counters(CounterKind::PlusOne, 1),
                ],
            )
            .permanents(
                P1,
                &[Permanent::new(THEIRS).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[RIPPLES])
            .actions(&[
                ME.casts(RIPPLES),
                Resolve,
                ME.picks_up_to(MINE),
                ME.picks_up_to(OTHER),
                ME.picks_up_to(THEIRS),
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(MINE),
                ME.done_picking(),
                ME.has(Zone::Battlefield, MINE, 0),
                ME.has(Zone::Battlefield, OTHER, 1),
                ME.counters(OTHER, CounterKind::PlusOne, 2),
                THEM.has(Zone::Battlefield, THEIRS, 1),
                THEM.counters(THEIRS, CounterKind::PlusOne, 2),
            ]),
        // Vorinclex has P0 put half of one counter, rounded down, so none was put this way.
        Scenario::new("Ripples of Potential can't phase out a permanent that got no counter")
            .interaction(&[VORINCLEX])
            .permanents(
                P0,
                &[Permanent::new(MINE).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[Card::Island, Card::Island])
            .battlefield(P1, &[VORINCLEX])
            .hand(P0, &[RIPPLES])
            .actions(&[
                ME.casts(RIPPLES),
                Resolve,
                ME.picks_up_to(MINE),
                ME.has(Zone::Graveyard, RIPPLES, 1),
                ME.has(Zone::Battlefield, MINE, 1),
                ME.counters(MINE, CounterKind::PlusOne, 1),
            ]),
Scenario::new("Ripples of Potential proliferates a Skitterfang and phases out the permanents it chose")
    .interaction(&[Card::AtraxasSkitterfang, Card::ArcboundJavelineer, Card::BlastZone, Card::ChandraPyromaster])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .permanents(P0, &[Permanent::new(Card::Island), Permanent::new(Card::Island), Permanent::new(Card::BlastZone).counters(CounterKind::Charge, 1), Permanent::new(Card::ArcboundJavelineer).counters(CounterKind::PlusOne, 1), Permanent::new(Card::ChandraPyromaster), Permanent::new(Card::AtraxasSkitterfang).counters(CounterKind::Oil, 3)])
    .hand(P0, &[Card::RipplesOfPotential])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::RipplesOfPotential),
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::BlastZone),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::ArcboundJavelineer),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::ChandraPyromaster),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::AtraxasSkitterfang),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::BlastZone),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::ArcboundJavelineer),
        Action::choose(P0, DecisionKind::ChooseUpTo, Card::ChandraPyromaster),
        Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Controls { player: P0, card: Card::BlastZone, count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::ArcboundJavelineer, count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::ChandraPyromaster, count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: Card::AtraxasSkitterfang, count: 1 }),
        Action::assert(Assertion::Counters { player: P0, card: Card::AtraxasSkitterfang, kind: CounterKind::Oil, count: 4 }),
    ]),
];
}
