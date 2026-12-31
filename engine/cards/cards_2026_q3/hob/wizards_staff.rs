// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizard's Staff {1}{U}
//! Artifact — Equipment
//!
//! Equipped creature has prowess. (Whenever its controller casts a noncreature spell, that creature
//! gets +1/+1 until end of turn.)
//! If a triggered ability of equipped creature triggers, that ability triggers an additional time.
//! Equip Wizard {1}
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Equip Wizard": a Wizard you control.
static WIZARD_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Wizard),
]))];

pub static CARD: CardDef = Printed::WizardsStaff
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Host,
                cause: TriggerCause::Any,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
        Ability::equip_quality(&WIZARD_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[Ability::prowess()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("wizard's staff doubles a death trigger of the equipped creature")
            .interaction(&["Heartfire Hero", "Altar of Dementia"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Heartfire Hero",
                    "Wizard's Staff",
                    "Altar of Dementia",
                    "Mountain",
                    "Mountain",
                    "Mountain",
                ],
            )
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate(P0, "Wizard's Staff", 3),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, "Altar of Dementia", 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
            ]),
        Scenario::new("wizard's staff gives a non wizard one prowess trigger")
            .interaction(&["Obsessive Search"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Grizzly Bears",
                    "Wizard's Staff",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                ],
            )
            .hand(P0, &["Obsessive Search"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate(P0, "Wizard's Staff", 3),
                Action::pass(P0),
                Action::cast(P0, "Obsessive Search"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Grizzly Bears",
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
        Scenario::new("prowess of the equipped creature triggers twice for one noncreature spell")
            .battlefield(
                P0,
                &[
                    Card::WizardsStaff,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Equipment])
            .actions(&[
                ME.activates(Card::WizardsStaff, 3),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Prop::Equipment),
                stack(3),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 3),
                ME.pt(Prop::GreenCreature, 2, 2),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
