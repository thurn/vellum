// Generated from the card store by `just card header`: notes go below the end marker.
//! Skybind {3}{W}{W}
//! Enchantment
//!
//! Constellation — Whenever this enchantment or another enchantment you control enters, exile
//! target nonenchantment permanent. Return that card to the battlefield under its owner's control
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread d7868595f287, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Skybind
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
