// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Colossus {6}{G}
//! Enchantment Creature — Giant, 6/6
//!
//! Constellation — Whenever this creature or another enchantment you control enters, double target
//! creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NyleasColossus
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
