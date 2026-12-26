// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Respite {W}{U}
//! Sorcery
//!
//! Exile target nonlegendary creature, then return it to the battlefield under its owner's control.
//! If it entered under your control, put a +1/+1 counter on it. Otherwise, tap it.
//! Flashback {1}{W}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallowedRespite
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            if_else(
                Condition::Is(those(), Filter::Whose(&Players::You)),
                &add_counters(those(), CounterKind::PlusOne, 1),
                &Effect::Tap(those()),
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{W}{U}"),
        parts: &[],
    }])
    .card();
