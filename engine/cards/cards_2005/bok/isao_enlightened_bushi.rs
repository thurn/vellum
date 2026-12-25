// Generated from the card store by `just card header`: notes go below the end marker.
//! Isao, Enlightened Bushi {2}{G}
//! Legendary Creature — Human Samurai, 2/1
//!
//! This spell can't be countered.
//! Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
//! {2}: Regenerate target Samurai.
// End of the generated card header.
// Provisional (unread 6ccac0fbd106, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IsaoEnlightenedBushi
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::bushido(2),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Samurai),
            ))
            .effect(&regenerate(target())),
    ])
    .card();
