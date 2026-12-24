// Generated from the card store by `just card header`: notes go below the end marker.
//! Whitewater Naiads {3}{U}{U}
//! Enchantment Creature — Nymph, 4/4
//!
//! Constellation — Whenever this creature or another enchantment you control enters, target
//! creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread d83374239a5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WhitewaterNaiads
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
