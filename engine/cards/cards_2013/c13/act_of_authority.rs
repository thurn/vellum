// Generated from the card store by `just card header`: notes go below the end marker.
//! Act of Authority {1}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, you may exile target artifact or enchantment.
//! At the beginning of your upkeep, you may exile target artifact or enchantment. If you do, its
//! controller gains control of this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_ENCHANTMENT: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::ENCHANTMENT),
    ]),
);

pub static CARD: CardDef = Printed::ActOfAuthority
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&ARTIFACT_OR_ENCHANTMENT)
            .effect(&may(you(), &exile(target()))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&ARTIFACT_OR_ENCHANTMENT)
            .effect(&sequence(&[
                may(you(), &exile(target())),
                if_then(
                    if_you_do(),
                    &modify(
                        this(),
                        &[Modification::ControlBy(&its_controller())],
                        Duration::Indefinite,
                    ),
                ),
            ])),
    ])
    .card();
