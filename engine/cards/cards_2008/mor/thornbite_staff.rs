// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornbite Staff {2}
//! Kindred Artifact — Shaman Equipment
//!
//! Equipped creature has "{2}, {T}: This creature deals 1 damage to any target" and "Whenever a
//! creature dies, untap this creature."
//! Whenever a Shaman creature enters, you may attach this Equipment to it.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Shaman),
    ])),
);

pub static CARD: CardDef = Printed::ThornbiteStaff
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{4}")),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(2, Reference::Name)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&Effect::Untap(this())),
    ])
    .card();
