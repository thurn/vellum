// Generated from the card store by `just card header`: notes go below the end marker.
//! Callow Jushi {1}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! At the beginning of the end step, if there are two or more ki counters on this creature, you may
//! flip it.
//!
//! Jaraku the Interloper
//! Legendary Creature — Spirit, 3/4
//!
//! Remove a ki counter from Jaraku: Counter target spell unless its controller pays {2}.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KI: Ability = Ability::triggered(&Trigger::casts(
    Players::You,
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Subtype(Subtype::Arcane),
    ]),
))
.effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1)));

const FLIP_WITH_TWO_KI: Ability =
    Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Ki),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&may(you(), &flip(this())));

const REMOVE_KI: Cost = Cost::of_parts(&[CostPart::remove(CounterKind::Ki)]);

pub static CARD: CardDef = card_with_shape(
    Card::CallowJushi,
    PrintedShape::CallowJushi,
    &[
        Printed::CallowJushi.abilities(&[KI, FLIP_WITH_TWO_KI]),
        Printed::JarakuTheInterloper.abilities(&[Ability::activated(REMOVE_KI)
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{2}")))]),
    ],
);
