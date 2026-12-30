// Generated from the card store by `just card header`: notes go below the end marker.
//! Delif's Cone {0}
//! Artifact
//!
//! {T}, Sacrifice this artifact: This turn, when target creature you control attacks and isn't
//! blocked, you may gain life equal to its power. If you do, it assigns no combat damage this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::DelifsCone
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::AttacksAndIsntBlocked,
                Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[
            may(
                you(),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Power(carried_object()),
                },
            ),
            if_then(
                if_you_do(),
                &change_rule(
                    &assigns_combat_damage(carried_object(), Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONE: &str = Card::DelifsCone;
    const ASSAULT: &str = Card::RelentlessAssault;
    const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

    /// Player 0 has the Cone, a 2/1 creature, and the mana and the sorcery for a second combat.
    const fn cone(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[ASSAULT])
            .battlefield(
                P0,
                &[
                    CONE,
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[ASSAULT])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Having gained life, the creature assigns no damage in the second combat either, and the
        // ability triggers there again.
        cone("Delif's Cone triggers in each combat of the turn").actions(&[
            ME.activates(CONE, 0),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.no(),
            ME.life(20),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(ASSAULT),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.yes(),
            ME.life(22),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
        // Its 2004-10-04 ruling, and what it leaves out: the ability still waits for a later combat
        // of the turn.
        cone("Delif's Cone activated after blocks waits for a later combat").actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.activates(CONE, 0),
            Resolve,
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.casts(ASSAULT),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.yes(),
            ME.life(22),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    ];
}
