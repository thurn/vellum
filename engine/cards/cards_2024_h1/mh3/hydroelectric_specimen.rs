// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydroelectric Specimen {2}{U}
//! Creature — Weird, 1/4
//!
//! Flash
//! When this creature enters, you may change the target of target instant or sorcery spell with a
//! single target to this creature.
//!
//! Hydroelectric Laboratory
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HydroelectricSpecimen,
    PrintedShape::HydroelectricSpecimen,
    &[
        Printed::HydroelectricSpecimen
            .keywords(Keywords::FLASH)
            .abilities(&[Ability::triggered(&Trigger::ENTERS)
                .target(
                    &TargetSpec::one(TargetKind::Spell, instant_or_sorcery())
                        .with_a_single_target(),
                )
                .effect(&may(
                    you(),
                    &Effect::OnStack(StackEffect::ChangeTargets {
                        of: target(),
                        how: TargetChange::ChangeOneTo(Objects::This),
                    }),
                ))]),
        Printed::HydroelectricLaboratory.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
    ],
);
