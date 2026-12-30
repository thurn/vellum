// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun-Blessed Guardian {1}{W}
//! Creature — Human Cleric, 2/2
//!
//! {5}{R/P}: Transform this creature. Activate only as a sorcery. ({R/P} can be paid with either
//! {R} or 2 life.)
//!
//! Furnace-Blessed Conqueror
//! Creature — Phyrexian Cleric, 3/3
//!
//! Whenever this creature attacks, create a tapped and attacking token that's a copy of it. Put a
//! +1/+1 counter on that token for each +1/+1 counter on this creature. Sacrifice that token at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SunBlessedGuardian,
    PrintedShape::SunBlessedGuardian,
    &[
        Printed::SunBlessedGuardian.abilities(&[Ability::activated(Cost::mana(mana("{5}{R/P}")))
            .as_a_sorcery()
            .effect(&transform(this()))]),
        Printed::FurnaceBlessedConqueror.abilities(&[
            whenever_attacks(&sequence(&[
                create_copies_arriving(
                    you(),
                    this(),
                    Amount::Fixed(1),
                    None,
                    &Arrival::attacking(each_opponent()),
                ),
                delay_with(1, those()),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Counters(Objects::This, CounterKind::PlusOne),
                },
            ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&sacrifice(carried_objects_you_control())),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Five lands pay the {5}, so {R/P} takes 2 life although the Mountain could make its red.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sun-Blessed Guardian pays life when every land is needed for the five")
                .battlefield(
                    P0,
                    &[
                        Card::SunBlessedGuardian,
                        Card::Mountain,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.activates(Card::SunBlessedGuardian, 0),
                    Resolve,
                    ME.life(18),
                    ME.controls("Furnace-Blessed Conqueror", 1),
                ]),
        ];
}
