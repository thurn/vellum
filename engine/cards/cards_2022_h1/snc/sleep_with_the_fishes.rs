// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleep with the Fishes {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature and you create a 1/1 blue Fish creature token with
//! "This token can't be blocked."
//! Enchanted creature doesn't untap during its controller's untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sleep with the Fishes
static FISH: CardDef = Token::FishToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::SleepWithTheFishes
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            create_tokens(you(), &FISH, 1),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .wordings(&[
        Wording::of(1).says_you_at(&[1]).joined(&[Join::And]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&FISH]);
