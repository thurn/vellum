// Generated from the card store by `just card header`: notes go below the end marker.
//! Retreat to Valakut {2}{R}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • Target creature gets +2/+0 until end of turn.
//! • Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 04208029fc3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RetreatToValakut
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ]))
        .landfall()])
    .card();
