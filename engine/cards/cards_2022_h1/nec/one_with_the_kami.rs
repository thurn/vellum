// Generated from the card store by `just card header`: notes go below the end marker.
//! One with the Kami {3}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! Whenever enchanted creature or another modified creature you control dies, create X 1/1
//! colorless Spirit creature tokens, where X is that creature's power. (Equipment, Auras you
//! control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The enchanted creature, or a modified creature you control.
const ENCHANTED_OR_MODIFIED_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    Subject::A(Filter::AnyOf(&[
        Filter::OneOf(&Objects::AttachedTo),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Modified,
        ]),
    ])),
);

static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::OneWithTheKami
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&ENCHANTED_OR_MODIFIED_DIES).effect(&create_tokens_arriving(
            you(),
            &SPIRIT,
            Amount::Power(Objects::TriggeredOn),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
