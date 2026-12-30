// Generated from the card store by `just card header`: notes go below the end marker.
//! Agrus Kos, Eternal Soldier {3}{W}
//! Legendary Creature — Spirit Soldier, 3/4
//!
//! Vigilance
//! Whenever Agrus Kos becomes the target of an ability that targets only it, you may pay {1}{R/W}.
//! If you do, copy that ability for each other creature you control that ability could target. Each
//! copy targets a different one of those creatures. ({R/W} can be paid with either {R} or {W}.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Copy that ability for each other creature you control that ability could target": the copies are
/// yours, whoever controls the ability.
static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::Other(&permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
    ]))),
});

pub static CARD: CardDef = Printed::AgrusKosEternalSoldier
    .keywords(Keywords::VIGILANCE)
    .abilities(
        &[Ability::triggered(&Trigger::becomes_only_target_of_ability(
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{R/W}")),
            if_then(if_you_do(), &COPY),
        ]))],
    )
    .card();
