// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnanimous Magistrate {5}{W}
//! Creature — Human Advisor, 3/4
//!
//! This creature enters with five reprieve counters on it.
//! Whenever another nontoken creature you control dies, if its mana value was 1 or greater, you may
//! remove that many reprieve counters from this creature. If you do, return that card to the
//! battlefield under its owner's control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{CostAction, ReferenceNoun, Removed, Subject};

/// The mana value the creature had as it died.
const ITS_MANA_VALUE: Amount = Amount::ManaValue(Objects::TriggeredOn);

const REMOVE: Cost = Cost::part(&CostPart::This(CostAction::RemoveCounters(
    Some(CounterKind::Reprieve),
    Removed::For(&ITS_MANA_VALUE),
)));

static ANOTHER_NONTOKEN_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MagnanimousMagistrate
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Reprieve,
            &Amount::Fixed(5),
        )),
        Ability::triggered(&ANOTHER_NONTOKEN_CREATURE_DIES)
            .only_if(&Condition::Compare(
                ITS_MANA_VALUE,
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may_pay_cost(you(), REMOVE),
                if_then(
                    if_you_do(),
                    &return_to_battlefield(Objects::TriggeredOnIn(Zone::Graveyard)),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGISTRATE: &str = Card::MagnanimousMagistrate;
    const ELK: &str = Prop::Vanilla;

    const FIVE: &[Permanent] = &[Permanent::new(MAGISTRATE).counters(CounterKind::Reprieve, 5)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature with mana value 1 returns for one counter")
            .interaction(&[Card::LightningBolt, Card::LlanowarElves])
            .permanents(P0, FIVE)
            .battlefield(P0, &[Card::LlanowarElves, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::LlanowarElves),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(Card::LlanowarElves, 1),
                ME.counters(MAGISTRATE, CounterKind::Reprieve, 4),
            ]),
        Scenario::new("A creature with mana value 0 asks nothing")
            .interaction(&[Card::LightningBolt])
            .permanents(P0, FIVE)
            .battlefield(P0, &[Card::Ornithopter, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::Ornithopter),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, Card::Ornithopter, 1),
                ME.counters(MAGISTRATE, CounterKind::Reprieve, 5),
            ]),
        Scenario::new(
            "A card that left the graveyard does not return, though the counters are paid",
        )
        .interaction(&[Card::LightningBolt, Card::TormodsCrypt])
        .permanents(P0, FIVE)
        .battlefield(P0, &[ELK, Card::Mountain, Card::TormodsCrypt])
        .hand(P0, &[Card::LightningBolt])
        .actions(&[
            ME.casts(Card::LightningBolt),
            ME.targets(ELK),
            Resolve,
            ME.activates(Card::TormodsCrypt, 0),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, ELK, 1),
            ME.controls(ELK, 0),
            ME.counters(MAGISTRATE, CounterKind::Reprieve, 3),
        ]),
    ];
}
