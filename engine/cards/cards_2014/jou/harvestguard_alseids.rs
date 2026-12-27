// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvestguard Alseids {2}{W}
//! Enchantment Creature — Nymph, 2/3
//!
//! Constellation — Whenever this creature or another enchantment you control enters, prevent all
//! damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (unread 584932a48fa9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HarvestguardAlseids
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::All,
            None,
            PreventSide::To,
            false,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
