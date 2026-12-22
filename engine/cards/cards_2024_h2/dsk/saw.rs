// Generated from the card store by `just card header`: notes go below the end marker.
//! Saw {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature attacks, you may sacrifice a permanent other than that creature or
//! this Equipment. If you do, draw a card.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// The creature that attacked, wherever this Equipment is by the time the ability resolves, and
/// this Equipment.
const THAT_CREATURE_OR_THIS: Filter = Filter::AnyOf(&[
    Filter::OneOf(&Objects::TriggeredOn),
    Filter::OneOf(&Objects::This),
]);

pub static CARD: CardDef = Printed::Saw
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo)).effect(
            &sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(you(), Filter::Not(&THAT_CREATURE_OR_THIS), 1),
                ),
                if_then(if_you_do(), &draw(you(), 1)),
            ]),
        ),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAW: &str = Card::Saw;

    /// Were the attacker or Saw among the permanents to sacrifice, the yes would be followed by
    /// a choice of which one.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Saw sacrifices neither the attacker nor itself, and draws a card")
                .battlefield(P0, &[SAW, Prop::Vanilla, Card::Plains, Card::Plains])
                .library(P0, &[Card::Island])
                .library(P1, &[Card::Island])
                .actions(&[
                    ME.activates(SAW, 2),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Graveyard, Card::Plains, 1),
                    ME.controls(Card::Plains, 1),
                    ME.controls(SAW, 1),
                    ME.controls(Prop::Vanilla, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(16),
                ]),
        ];
}
