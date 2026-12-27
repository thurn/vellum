// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Ice {U}
//! Sorcery
//!
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Awaken 3—{4}{U} (If you cast this spell for {4}{U}, also put three +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushOfIce
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        ])
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(nth_target(1), 3),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{4}{U}"),
        counters: 3,
    }])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
