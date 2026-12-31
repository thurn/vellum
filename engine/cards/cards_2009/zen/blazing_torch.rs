// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Torch {1}
//! Artifact — Equipment
//!
//! Equipped creature can't be blocked by Vampires or Zombies.
//! Equipped creature has "{T}, Sacrifice Blazing Torch: Blazing Torch deals 2 damage to any
//! target."
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlazingTorch
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&Filter::AnyOf(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Subtype(Subtype::Zombie),
            ])),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_granter(),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&damage_from(
        granter(),
        &Recipients::target(SpecIx::new(0)),
        Amount::Fixed(2),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Masterwork copy of Blazing Torch is thrown, not the original")
                .interaction(&[Card::MasterworkOfIngenuity])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::Plains, Card::Plains, "Silvercoat Lion"])
                .hand(P0, &[Card::MasterworkOfIngenuity])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::BlazingTorch])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::MasterworkOfIngenuity),
                    Action::choose(P0, DecisionKind::ChooseUpTo, Card::BlazingTorch),
                    Action::activate(P0, Card::BlazingTorch, 2),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate_granted(P0, "Silvercoat Lion", 0),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 18,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Silvercoat Lion",
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::BlazingTorch,
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: Card::BlazingTorch,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::MasterworkOfIngenuity),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::BlazingTorch),
                        count: 0,
                    }),
                ]),
        ];
}
