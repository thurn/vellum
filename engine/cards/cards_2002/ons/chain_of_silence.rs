// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain of Silence {1}{W}
//! Instant
//!
//! Prevent all damage target creature would deal this turn. That creature's controller may
//! sacrifice a land of their choice. If the player does, they may copy this spell and may choose a
//! new target for that copy.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainOfSilence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                false,
            ),
            may_pay_cost(
                its_controller(),
                Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))),
            ),
            if_then(
                Condition::Did,
                &may(
                    its_controller(),
                    &copy_spell_for(its_controller(), Objects::This),
                ),
            ),
        ]))])
    .card();
