// Generated from the card store by `just card header`: notes go below the end marker.
//! Perplexing Chimera {4}{U}
//! Enchantment Creature — Chimera, 3/3
//!
//! Whenever an opponent casts a spell, you may exchange control of this creature and that spell. If
//! you do, you may choose new targets for the spell. (If the spell becomes a permanent, you control
//! that permanent.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerplexingChimera
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[
                may(you(), &exchange_control(this(), Objects::TriggeredOn)),
                if_then(
                    if_you_do(),
                    &Effect::OnStack(StackEffect::ChangeTargets {
                        of: Objects::TriggeredOn,
                        how: TargetChange::ChooseNew,
                    }),
                ),
            ],
        )),
    ])
    .card();
