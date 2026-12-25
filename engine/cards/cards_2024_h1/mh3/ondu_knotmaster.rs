// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Knotmaster {2}{W}{B}
//! Creature — Kor Rogue, 2/2
//!
//! Lifelink
//! Whenever another modified creature you control dies, put two +1/+1 counters on this creature.
//!
//! Throw a Line {W}{B}
//! Sorcery — Adventure
//!
//! Distribute two +1/+1 counters among one or two target creatures. (Then exile this card. You may
//! cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Modified,
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::OnduKnotmaster,
    PrintedShape::OnduKnotmaster,
    &[
        Printed::OnduKnotmaster
            .keywords(Keywords::LIFELINK)
            .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                2,
            ))]),
        Printed::ThrowALine.abilities(&[Ability::spell()
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&distribute_counters(CounterKind::PlusOne, 2))]),
    ],
);
