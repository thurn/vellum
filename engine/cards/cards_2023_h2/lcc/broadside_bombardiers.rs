// Generated from the card store by `just card header`: notes go below the end marker.
//! Broadside Bombardiers {2}{R}
//! Creature — Goblin Pirate, 2/2
//!
//! Menace, haste
//! Boast — Sacrifice another creature or artifact: This creature deals damage equal to 2 plus the
//! sacrificed permanent's mana value to any target. (Activate only if this creature attacked this
//! turn and only once each turn.)
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BroadsideBombardiers
    .keywords(Keywords::HASTE.union(Keywords::MENACE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
            ]),
        )]))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Plus(2, &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice))),
        })
        .boast(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOMBARDIERS: &str = Card::BroadsideBombardiers;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Broadside Bombardiers deals 2 plus a sacrificed creature's mana value")
            .battlefield(P0, &[BOMBARDIERS, Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BOMBARDIERS),
                ME.done_attacking(),
                ME.activates(BOMBARDIERS, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(15),
            ]),
        Scenario::new("Broadside Bombardiers boasts in the end step for 2 plus a sacrificed artifact's mana value")
            .battlefield(P0, &[BOMBARDIERS, Prop::Artifact])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BOMBARDIERS),
                advance_to(1, TurnStep::End),
                // Combat damage dealt 2, then the boast deals 2 plus 1.
                ME.activates(BOMBARDIERS, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(15),
            ]),
        // The back face has no mana cost: a double-faced permanent with its back face up has the
        // mana value of its front face, {1}{G} here, so the boast deals 2 plus 2.
        Scenario::new(
            "Broadside Bombardiers counts the front face's mana value of a transformed permanent",
        )
        .interaction(&[Card::OutlandLiberator])
        .battlefield(P0, &[BOMBARDIERS])
        .permanents(P0, &[Permanent::new(Card::OutlandLiberator).transformed()])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BOMBARDIERS),
            ME.done_attacking(),
            ME.activates(BOMBARDIERS, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    ];
}
