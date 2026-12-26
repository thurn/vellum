// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Combustion {2}{R}{R}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Whenever you and/or at least one permanent you control becomes the target of a spell or ability
//! an opponent controls, this enchantment deals 2 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LeylineOfCombustion
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::BecomesTargetOfSpellOrAbility,
                Subject::A(Filter::Whose(&Players::You)),
            )
            .whose(Players::EachOpponent)
            .or_you(),
        )
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEYLINE: &str = Card::LeylineOfCombustion;
    const BOLT: &str = Card::LightningBolt;
    const FORKED: &str = Card::ForkedBolt;
    const MYR: &str = Card::GoldMyr;

    pub const SCENARIOS: &[Scenario] = &[
        // A spell that targets only its controller's opponent, the player.
        Scenario::new("Leyline of Combustion hears a spell that targets only its controller")
            .interaction(&[BOLT])
            .battlefield(P0, &[LEYLINE])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                THEM.life(18),
                Resolve,
                ME.life(17),
            ]),
        // Ruling: "If a spell targets you and/or a permanent you control multiple times, or if
        // a spell targets you and one or more permanents you control, Leyline of Combustion's
        // triggered ability triggers once."
        Scenario::new("Leyline of Combustion triggers once for a spell that targets two of yours")
            .interaction(&[FORKED, MYR])
            .battlefield(P0, &[LEYLINE, MYR])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[FORKED])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(FORKED),
                THEM.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                THEM.targets_player(ME),
                THEM.targets(MYR),
                Resolve,
                THEM.life(18),
                Resolve,
                ME.life(19),
                THEM.life(18),
            ]),
    ];
}
