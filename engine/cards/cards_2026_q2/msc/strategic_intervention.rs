// Generated from the card store by `just card header`: notes go below the end marker.
//! Strategic Intervention {1}{W}
//! Enchantment
//!
//! Whenever a creature you control attacks alone, it gets +1/+1 until end of turn. Tap up to one
//! target creature defending player controls.
// End of the generated card header.
// Provisional (unread fcfdc01ef8c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::StrategicIntervention
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            modify(
                that_card(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
