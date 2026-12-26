// Generated from the card store by `just card header`: notes go below the end marker.
//! Enthralling Hold {3}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You can't choose an untapped creature as this spell's target as you cast it.
//! You control enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AN_UNTAPPED_CREATURE: RuleChange = RuleChange::cant_target_when_casting(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Tapped),
]));

pub static CARD: CardDef = Printed::EnthrallingHold
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&AN_UNTAPPED_CREATURE).on_the_stack(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Enthralling Hold takes the tapped creature, the only one it may target")
                .hand(P0, &[Card::EnthrallingHold])
                .battlefield(P0, &[Card::Island; 5])
                .permanents(P1, &[Permanent::new(Prop::Vanilla).tapped()])
                .battlefield(P1, &[Prop::Flier])
                .actions(&[
                    ME.casts(Card::EnthrallingHold),
                    // The only candidate is chosen without asking.
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    THEM.controls(Prop::Flier, 1),
                ]),
        ];
}
