// Generated from the card store by `just card header`: notes go below the end marker.
//! Rising Miasma {3}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn.
//! Awaken 3—{5}{B}{B} (If you cast this spell for {5}{B}{B}, also put three +1/+1 counters on
//! target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RisingMiasma
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        )
        .effect(&sequence(&[
            modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(target(), 3),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{5}{B}{B}"),
        counters: 3,
    }])
    .card();
