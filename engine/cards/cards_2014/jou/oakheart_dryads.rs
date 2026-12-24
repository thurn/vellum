// Generated from the card store by `just card header`: notes go below the end marker.
//! Oakheart Dryads {2}{G}
//! Enchantment Creature — Nymph Dryad, 2/3
//!
//! Constellation — Whenever this creature or another enchantment you control enters, target
//! creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b407eb6ef0d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OakheartDryads
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
