// Generated from the card store by `just card header`: notes go below the end marker.
//! Heirloom Auntie {2}{B}
//! Creature — Goblin Warlock, 4/4
//!
//! This creature enters with two -1/-1 counters on it.
//! Whenever another creature you control dies, surveil 1, then remove a -1/-1 counter from this
//! creature. (To surveil 1, look at the top card of your library. You may put it into your
//! graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HeirloomAuntie
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            surveil(you(), 1),
            remove_counters(this(), CounterKind::MinusOne, 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUNTIE: &str = Card::HeirloomAuntie;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Heirloom Auntie removes a -1/-1 counter when another creature dies")
                .at(1, P0, TurnStep::PrecombatMain)
                .permanents(
                    P0,
                    &[
                        Permanent::new(AUNTIE).counters(CounterKind::MinusOne, 2),
                        Permanent::new(Prop::Vanilla),
                    ],
                )
                .battlefield(P1, &[Prop::GreenWhiteCreature])
                .library(P0, &[Card::Swamp])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.answers(DecisionKind::Attacker, Pick::Done),
                    THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                    ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.counters(AUNTIE, CounterKind::MinusOne, 1),
                ]),
        ];
}
