// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldenhide Ox {5}{G}
//! Enchantment Creature — Ox, 5/4
//!
//! Constellation — Whenever this creature or another enchantment you control enters, target
//! creature must be blocked this turn if able.
// End of the generated card header.
// Provisional (unread 0de34ee9e844, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GoldenhideOx
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustBeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
