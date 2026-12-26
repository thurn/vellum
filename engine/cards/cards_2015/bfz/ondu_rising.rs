// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Rising {1}{W}
//! Sorcery
//!
//! Whenever a creature attacks this turn, it gains lifelink until end of turn.
//! Awaken 4—{4}{W} (If you cast this spell for {4}{W}, also put four +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OnduRising
    .abilities(&[
        Ability::spell()
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))
                .if_paid(CastingKind::Awaken),
            )
            .effect(&sequence(&[
                grant_trigger(1),
                if_then(
                    Condition::Paid(CastingKind::Awaken),
                    &awaken_land(target(), 4),
                ),
            ])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::A(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::Awaken {
        cost: mana("{4}{W}"),
        counters: 4,
    }])
    .card();
