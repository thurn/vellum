// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage, Crimson Chaos {2}{B}{R}
//! Legendary Creature — Symbiote Villain, 4/3
//!
//! Trample
//! When Carnage enters, return target creature card with mana value 3 or less from your graveyard
//! to the battlefield. It gains "This creature attacks each combat if able" and "When this creature
//! deals combat damage to a player, sacrifice it."
//! Mayhem {B}{R}
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This creature attacks each combat if able."
static ATTACKS_EACH_COMBAT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(Objects::This),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CarnageCrimsonChaos
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{B}{R}"))])
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            mana_value_at_most(3),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            modify(
                those(),
                &[Modification::grant(0), Modification::grant(1)],
                Duration::Indefinite,
            ),
        ]))])
    .grants(&[
        Ability::rule_change(&ATTACKS_EACH_COMBAT),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARNAGE: &str = Card::CarnageCrimsonChaos;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature Carnage returned is sacrificed only for its own combat damage to a player:
        // here a creature blocks it, and Carnage deals the damage.
        Scenario::new("the returned creature stays when a creature blocks it")
            .battlefield(
                P0,
                &[Card::Swamp, Card::Swamp, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[CARNAGE])
            .graveyard(P0, &[BEARS])
            .battlefield(P1, &[Card::WallOfStone])
            .actions(&[
                ME.casts(CARNAGE),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(CARNAGE),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfStone),
                THEM.chooses(DecisionKind::BlockTarget, BEARS),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.controls(BEARS, 1),
            ]),
    ];
}
