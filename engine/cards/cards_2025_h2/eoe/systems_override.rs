// Generated from the card store by `just card header`: notes go below the end marker.
//! Systems Override {2}{R}
//! Sorcery
//!
//! Gain control of target artifact or creature until end of turn. Untap that permanent. It gains
//! haste until end of turn. If it's a Spacecraft, put ten charge counters on it. If you do, remove
//! ten charge counters from it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SystemsOverride
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ])))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Is(target(), Filter::Subtype(Subtype::Spacecraft)),
                    &sequence(&[
                        add_counters(target(), CounterKind::Charge, 10),
                        if_then(Condition::Did, &delay_with(1, target())),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&remove_counters(carried_object(), CounterKind::Charge, 10)),
    ])
    .card();
