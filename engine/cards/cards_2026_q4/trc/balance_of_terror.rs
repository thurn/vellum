// Generated from the card store by `just card header`: notes go below the end marker.
//! Balance of Terror {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy up to one other target artifact or enchantment.
//! II, III — Exile up to one other target permanent you control. Return that card to the
//! battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalanceOfTerror
    .abilities(&[
        Ability::chapter(1)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                )
                .other(),
            )
            .effect(&destroy(target())),
        Ability::chapters::<2, 3>()
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Whose(&Players::You)).other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
