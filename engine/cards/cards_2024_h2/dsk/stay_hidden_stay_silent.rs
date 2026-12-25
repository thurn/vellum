// Generated from the card store by `just card header`: notes go below the end marker.
//! Stay Hidden, Stay Silent {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, tap enchanted creature.
//! Enchanted creature doesn't untap during its controller's untap step.
//! {4}{U}{U}: Shuffle enchanted creature into its owner's library, then manifest dread. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StayHiddenStaySilent
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Tap(Objects::AttachedTo)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{4}{U}{U}")))
            .as_a_sorcery()
            .effect(&sequence(&[
                shuffle_into(Players::OwnerOf(Objects::AttachedTo), Objects::AttachedTo),
                manifest_dread(you()),
            ])),
    ])
    .wordings(&[Wording::of(3).joined(&[Join::Then])])
    .card();
