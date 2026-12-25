// Generated from the card store by `just card header`: notes go below the end marker.
//! Daxos's Torment {3}{B}
//! Enchantment
//!
//! Constellation — Whenever this enchantment or another enchantment you control enters, this
//! enchantment becomes a 5/5 Demon creature with flying and haste in addition to its other types
//! until end of turn.
// End of the generated card header.
// Provisional (unread ee8dd8226d58, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DaxossTorment
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Demon),
        ],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
