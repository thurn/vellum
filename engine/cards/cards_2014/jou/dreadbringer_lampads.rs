// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadbringer Lampads {4}{B}
//! Enchantment Creature — Nymph, 4/2
//!
//! Constellation — Whenever this creature or another enchantment you control enters, target
//! creature gains intimidate until end of turn. (It can't be blocked except by artifact creatures
//! and/or creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread c6568c226a14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DreadbringerLampads
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INTIMIDATE)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
