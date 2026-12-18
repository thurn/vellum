// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter Twin {2}{R}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{T}: Create a token that's a copy of this creature, except it has haste.
//! Exile that token at the beginning of the next end step."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplinterTwin
    .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::HASTE)])])
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        // The delayed ability the granted ability creates (ability 2). It exiles the token
        // whoever controls it and even if Splinter Twin has left.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        create_copy_except(you(), Objects::This, ExceptIx::new(0)),
        delay_with(2, those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWIN: &str = Card::SplinterTwin;
    const CREATURE: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Splinter Twin's token has haste and is exiled at end of turn")
                .battlefield(P0, &[Card::Mountain; 4])
                .permanents(P0, &[Permanent::new(CREATURE)])
                .hand(P0, &[TWIN])
                .actions(&[
                    ME.casts(TWIN),
                    Resolve,
                    Action::activate_granted(P0, CREATURE, 0),
                    Resolve,
                    ME.controls(CREATURE, 2),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(CREATURE),
                    advance_to(1, TurnStep::DeclareAttackers),
                    ME.attacking(CREATURE, 1),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(CREATURE, 1),
                ]),
        ];
}
