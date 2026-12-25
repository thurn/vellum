// Generated from the card store by `just card header`: notes go below the end marker.
//! Weakstone's Subjugation {U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! When this Aura enters, you may pay {3}. If you do, tap enchanted permanent.
//! Enchanted permanent doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (unread f114ad693282, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeakstonesSubjugation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        when_enters(&sequence(&[
            may_pay(you(), mana("{3}")),
            if_then(if_you_do(), &Effect::Tap(Objects::AttachedTo)),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
