// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Squeak {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each creature you control with base power or toughness 1.
//! Whenever a Hamster, Mouse, Rat, or Squirrel you control enters, you may attach this Equipment to
//! that creature.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BASE_ONE: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::AnyOf(&[base_power_is(1), base_toughness_is(1)]),
])));

const SMALL_CRITTER_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Hamster),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Mouse),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[Filter::Subtype(Subtype::Rat), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Subtype(Subtype::Squirrel),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::SwordOfTheSqueak
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(&BASE_ONE, &BASE_ONE)],
        }),
        Ability::triggered(&SMALL_CRITTER_ENTERS).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
