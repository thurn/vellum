// Generated from the card store by `just card header`: notes go below the end marker.
//! Incubation Druid {1}{G}
//! Creature — Elf Druid, 0/2
//!
//! {T}: Add one mana of any type that a land you control could produce. If this creature has a
//! +1/+1 counter on it, add three mana of that type instead.
//! {3}{G}{G}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters on
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);
static HAS_A_COUNTER: Condition = Condition::Is(Objects::This, with_counter(CounterKind::PlusOne));
static TERMS: [Term; 1] = [Term::could_produce_uniform(
    &LAND_YOU_CONTROL,
    Amount::If {
        condition: &HAS_A_COUNTER,
        then: &Amount::Fixed(3),
        otherwise: &Amount::Fixed(1),
    },
)];

pub static CARD: CardDef = Printed::IncubationDruid
    .abilities(&[
        Ability::mana_of(Cost::TAP, &TERMS),
        Ability::activated(Cost::mana(mana("{3}{G}{G}"))).effect(&Effect::Adapt(3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Incubation Druid with a counter makes three mana of one type")
                .permanents(
                    P0,
                    &[
                        Permanent::new(Card::IncubationDruid).counters(CounterKind::PlusOne, 1),
                        Permanent::new(Card::Forest),
                    ],
                )
                .actions(&[
                    ME.activates(Card::IncubationDruid, 0),
                    ME.mana(ManaColor::Green, 3),
                ]),
        ];
}
