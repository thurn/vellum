// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Desecrator {4}{B}{B}
//! Creature — Zombie, 4/4
//!
//! Menace
//! When this creature enters or dies, exile another card from a graveyard. When you do, choose one
//! —
//! • Remove X counters from target permanent, where X is the mana value of the exiled card.
//! • Target creature an opponent controls gets -X/-X until end of turn, where X is the mana value
//! of the exiled card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Exile a card from any graveyard, then "when you do". The card that died is not "another" one;
/// entering, the permanent is in no graveyard and the filter excludes nothing.
static EXILE_ANOTHER: Effect = sequence(&[
    choose(
        you(),
        cards_in(
            Zone::Graveyard,
            &Players::EachPlayer,
            Filter::Not(&Filter::OneOf(&Objects::TriggeredOnIn(Zone::Graveyard))),
        ),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile(those()),
    reflexive_carrying_objects(Condition::Did, 2, &those()),
]);

pub static CARD: CardDef = Printed::CemeteryDesecrator
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&EXILE_ANOTHER),
        Ability::triggered(&Trigger::DIES)
            .effect(&EXILE_ANOTHER)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::REFLEXIVE)
            .where_x()
            .choosing(&Modal::choose_one(&[
                Mode::new(
                    &Effect::Counters(CounterEffect::RemoveCounters {
                        objects: target(),
                        kind: None,
                        count: Amount::ManaValue(carried_object()),
                        up_to: false,
                    }),
                    &[TargetSpec::permanent(Filter::Any)],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::minus_pt_by(
                            &Amount::ManaValue(carried_object()),
                            &Amount::ManaValue(carried_object()),
                        )],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::permanent(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]))],
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Cemetery Desecrator can't exile itself when it dies")
                .permanents(
                    P0,
                    &[Permanent::new(Card::CemeteryDesecrator).counters(CounterKind::MinusOne, 4)],
                )
                .actions(&[
                    Resolve,
                    ME.has(Zone::Graveyard, Card::CemeteryDesecrator, 1),
                ]),
        ];
}
