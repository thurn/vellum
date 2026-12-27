// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemesis Trap {4}{B}{B}
//! Instant — Trap
//!
//! If a white creature is attacking, you may pay {B}{B} rather than pay this spell's mana cost.
//! Exile target attacking creature. Create a token that's a copy of that creature. Exile it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NemesisTrap
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                exile(target()),
                create_copy(you(), target()),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::WHITE),
                Filter::Attacking,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        mana("{B}{B}"),
        &[],
    )])
    .card();
