// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Drift {2}{W}
//! Enchantment
//!
//! Whenever you cycle this card or cycle another card while this enchantment is on the battlefield,
//! you may exile target creature. If you do, return that card to the battlefield under its owner's
//! control at the beginning of the next end step.
//! Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const MAY_EXILE: Effect = may(
    you(),
    &sequence(&[
        exile(target()),
        if_then(Condition::Did, &delay_with(2, those())),
    ]),
);

pub static CARD: CardDef = Printed::AstralDrift
    .abilities(&[
        Ability::when_cycled(&MAY_EXILE).target(&TargetSpec::creature()),
        Ability::triggered(
            &const { Trigger::cycles(Players::You, Subject::Another(Filter::Any)) },
        )
        .target(&TargetSpec::creature())
        .effect(&MAY_EXILE),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
        Ability::cycling(mana("{2}{W}")),
    ])
    .card();
