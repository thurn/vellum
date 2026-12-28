// Generated from the card store by `just card header`: notes go below the end marker.
//! Sensei Golden-Tail {1}{W}
//! Legendary Creature — Fox Samurai, 2/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {1}{W}, {T}: Put a training counter on target creature. That creature gains bushido 1 and
//! becomes a Samurai in addition to its other creature types. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SenseiGoldenTail
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Training, 1),
                modify(
                    target(),
                    &[
                        Modification::grant(0),
                        Modification::AddSubtype(Subtype::Samurai),
                    ],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .grants(&[Ability::bushido(1)])
    .card();
