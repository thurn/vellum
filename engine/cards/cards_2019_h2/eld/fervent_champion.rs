// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Champion {R}
//! Creature — Human Knight, 1/1
//!
//! First strike, haste
//! Whenever this creature attacks, another target attacking Knight you control gets +1/+0 until end
//! of turn.
//! Equip abilities you activate that target this creature cost {3} less to activate.
// End of the generated card header.
// Provisional (unread 0af85aefec1e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerventChampion
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Knight),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 3,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: Some(&Filter::OneOf(&Objects::This)),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("testferventchampion")
        .titled("Fervent Champion pays three less to equip Sword of Fire and Ice")
        .interaction(&["Sword of Fire and Ice"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Fervent Champion", "Sword of Fire and Ice"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::activate(P0, "Sword of Fire and Ice", 2),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Pt {
                player: P0,
                card: "Fervent Champion",
                token: false,
                power: 3,
                toughness: 3,
            }),
        ])];
}
