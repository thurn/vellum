// Generated from the card store by `just card header`: notes go below the end marker.
//! Boldwyr Intimidator {5}{R}{R}
//! Creature — Giant Warrior, 5/5
//!
//! Cowards can't block Warriors.
//! {R}: Target creature becomes a Coward until end of turn.
//! {2}{R}: Target creature becomes a Warrior until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoldwyrIntimidator
    .abilities(&[
        Ability::rule_change(&blocked_by(
            permanents(Filter::Subtype(Subtype::Warrior)),
            BlockedBy::Matching(&Filter::Subtype(Subtype::Coward)),
        )),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::SetSubtype(Subtype::Coward)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::SetSubtype(Subtype::Warrior)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANT: &str = Card::BoldwyrIntimidator;
    const RED: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("A new Warrior attacks past a new Coward")
        .battlefield(P0, &[GIANT, Prop::Vanilla, RED, RED, RED, RED])
        .battlefield(P1, &[Prop::GreenCreature])
        .actions(&[
            ME.activates(GIANT, 1),
            ME.targets(Prop::GreenCreature),
            Resolve,
            THEM.has_subtype(Prop::GreenCreature, Subtype::Coward, true),
            ME.activates(GIANT, 2),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.has_subtype(Prop::Vanilla, Subtype::Warrior, true),
            ME.has_subtype(Prop::Vanilla, Subtype::Elk, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            advance_to(2, TurnStep::PrecombatMain),
            ME.has_subtype(Prop::Vanilla, Subtype::Elk, true),
            THEM.has_subtype(Prop::GreenCreature, Subtype::Coward, false),
        ])];
}
