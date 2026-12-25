// Generated from the card store by `just card header`: notes go below the end marker.
//! Strider, Ranger of the North {2}{R}{G}
//! Legendary Creature — Human Ranger, 4/4
//!
//! Landfall — Whenever a land you control enters, target creature gets +1/+1 until end of turn.
//! Then if that creature has power 4 or greater, it gains first strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StriderRangerOfTheNorth
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Is(target(), power_at_least(4)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
