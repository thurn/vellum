// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbreakable Formation {2}{W}
//! Instant
//!
//! Creatures you control gain indestructible until end of turn.
//! Addendum — If you cast this spell during your main phase, put a +1/+1 counter on each of those
//! creatures and they gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

const YOURS: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::UnbreakableFormation
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            YOURS,
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        if_then(
            ADDENDUM,
            &sequence(&[
                add_counters(YOURS, CounterKind::PlusOne, 1),
                modify(
                    YOURS,
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .flavor_words(&[FlavorWord::last(0, "Addendum")])
    .card();
