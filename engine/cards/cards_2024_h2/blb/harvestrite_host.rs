// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvestrite Host {2}{W}
//! Creature — Rabbit Citizen, 3/3
//!
//! Whenever this creature or another Rabbit you control enters, target creature you control gets
//! +1/+0 until end of turn. Then draw a card if this is the second time this ability has resolved
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::HarvestriteHost
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Rabbit), yours()])),
    ))
    .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
    .effect(&sequence(&[
        modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::TimesResolvedThisTurn,
                Comparison::Equal,
                Amount::Fixed(2),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();
