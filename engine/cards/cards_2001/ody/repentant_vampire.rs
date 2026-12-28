// Generated from the card store by `just card header`: notes go below the end marker.
//! Repentant Vampire {3}{B}{B}
//! Creature — Vampire, 3/3
//!
//! Flying
//! Whenever a creature dealt damage by this creature this turn dies, put a +1/+1 counter on this
//! creature.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature is white
//! and has "{T}: Destroy target black creature."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);
const DAMAGED_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::RepentantVampire
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&DAMAGED_DIES).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(THRESHOLD),
            modifications: &[
                Modification::SetColors(Colors::WHITE),
                Modification::grant(0),
            ],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ])))
        .effect(&destroy(target()))])
    .card();
