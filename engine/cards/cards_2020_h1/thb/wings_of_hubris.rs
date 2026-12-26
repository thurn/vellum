// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of Hubris {2}
//! Artifact — Equipment
//!
//! Equipped creature has flying.
//! Sacrifice this Equipment: Equipped creature can't be blocked this turn. Sacrifice it at the
//! beginning of the next end step.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfHubris
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::SACRIFICE])).effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(Objects::AttachedTo),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            delay_with(3, Objects::AttachedTo),
        ])),
        Ability::equip(mana("{1}")),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sacrifice(permanents(Filter::All(&[
                yours(),
                Filter::OneOf(&carried_object()),
            ]))),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINGS: &str = Card::WingsOfHubris;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The equipped creature is sacrificed at the next end step")
                .battlefield(P0, &[WINGS, Prop::Vanilla, Card::Plains])
                .actions(&[
                    ME.activates(WINGS, 2),
                    Resolve,
                    ME.activates(WINGS, 1),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
