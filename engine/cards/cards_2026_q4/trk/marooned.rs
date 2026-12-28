// Generated from the card store by `just card header`: notes go below the end marker.
//! Marooned {U}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! When this Aura enters, you may pay {3}. If you do, tap enchanted permanent.
//! Enchanted permanent doesn't untap during its controller's untap step and can't be beamed up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Marooned
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::CREATURE),
        ))),
        when_enters(&sequence(&[
            may_pay(you(), mana("{3}")),
            if_then(if_you_do(), &Effect::Tap(Objects::AttachedTo)),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::AttachedTo,
                rule: PermanentRule::CantBeBeamedUp,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
