// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Scribe {1}{W}
//! Creature — Human Artificer, 1/3
//!
//! Metalcraft — {T}: You get {E} (an energy counter). Activate only if you control three or more
//! artifacts.
//! Whenever you get one or more {E} during your turn, creatures you control get +1/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACTS_YOU_CONTROL: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::BrotherhoodScribe
    .abilities(&[
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                ARTIFACTS_YOU_CONTROL,
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::triggered(&Trigger::gets_counters(Players::You, CounterKind::Energy))
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
