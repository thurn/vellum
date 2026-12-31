// Generated from the card store by `just card header`: notes go below the end marker.
//! Laccolith Rig {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature becomes blocked, you may have it deal damage equal to its power to
//! target creature. If you do, the first creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static BLOCKED: Trigger = Trigger::of(
    TriggerEvent::BecomesBlocked { by: None },
    Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::LaccolithRig
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&BLOCKED)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may(
                    you(),
                    &damage_from(
                        Objects::TriggeredOn,
                        &Recipients::Permanents(target()),
                        Amount::Power(Objects::TriggeredOn),
                    ),
                ),
                if_then(
                    if_you_do(),
                    &change_rule(
                        &assigns_combat_damage(Objects::TriggeredOn, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Laccolith Rig's creature assigns no combat damage though its damage is prevented",
    )
    .interaction(&[Card::GlitteringLion])
    .hand(P0, &[Card::LaccolithRig])
    .battlefield(P0, &[Card::Mountain, Prop::GreenCreature])
    .battlefield(P1, &[Prop::Vanilla, Card::GlitteringLion])
    .actions(&[
        ME.casts(Card::LaccolithRig),
        ME.targets(Prop::GreenCreature),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::GreenCreature),
        THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        ME.targets(Card::GlitteringLion),
        Resolve,
        ME.yes(),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.has(Zone::Battlefield, Card::GlitteringLion, 1),
        THEM.has(Zone::Battlefield, Prop::Vanilla, 1),
        ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
    ])];
}
