// Generated from the card store by `just card header`: notes go below the end marker.
//! Choking Miasma {1}{B}{B}
//! Sorcery
//!
//! Kicker {G} (You may pay an additional {G} as you cast this spell.)
//! If this spell was kicked, put a +1/+1 counter on a creature you control.
//! All creatures get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChokingMiasma
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::PlusOne, 1),
            ]),
        ),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
