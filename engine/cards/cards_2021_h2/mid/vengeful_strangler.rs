// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Strangler {1}{B}
//! Creature — Human Rogue, 2/1
//!
//! This creature can't block.
//! When this creature dies, return it to the battlefield transformed under your control attached to
//! target creature or planeswalker an opponent controls.
//!
//! Strangling Grasp
//! Enchantment — Aura
//!
//! Enchant creature or planeswalker an opponent controls
//! At the beginning of your upkeep, enchanted permanent's controller sacrifices a nonland permanent
//! of their choice, then that player loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature or planeswalker an opponent controls".
const VICTIM: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Whose(&Players::EachOpponent),
]);

/// "Enchanted permanent's controller", read once before the sacrifice, which may take the
/// enchanted permanent itself, so that "that player" still loses 1 life.
const HOSTS_CONTROLLER: Players = controller_of(Objects::AttachedTo);

pub static CARD: CardDef = card_with_shape(
    Card::VengefulStrangler,
    PrintedShape::VengefulStrangler,
    &[
        Printed::VengefulStrangler.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Block(Objects::This),
                when: When::Never,
            }),
            Ability::triggered(&Trigger::DIES)
                .target(&TargetSpec::permanent(VICTIM))
                .effect(&return_transformed_attached(
                    this_card_in_graveyard(),
                    you(),
                    Recipients::Permanents(target()),
                )),
        ]),
        Printed::StranglingGrasp.abilities(&[
            Ability::spell().target(&TargetSpec::permanent(VICTIM)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &for_each_player(
                    HOSTS_CONTROLLER,
                    &sequence(&[
                        sacrifice_chosen(that_player(), nonland(), 1),
                        lose_life(that_player(), 1),
                    ]),
                ),
            ),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRANGLER: &str = Card::VengefulStrangler;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Strangling Grasp makes its host's controller sacrifice the host and still lose 1 life",
        )
        .battlefield(P0, &[STRANGLER])
        .permanents(P1, &[Permanent::new(Prop::GreenWhiteCreature)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STRANGLER),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Draw),
            THEM.life(19),
        ]),
        Scenario::new("Strangling Grasp still drains after it is returned to hand in response")
            .battlefield(P0, &[STRANGLER])
            .permanents(P1, &[Permanent::new(Prop::GreenWhiteCreature)])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(STRANGLER),
                THEM.passes(),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.life(20),
                Resolve,
                ME.has(Zone::Hand, STRANGLER, 1),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.life(19),
            ]),
    ];
}
