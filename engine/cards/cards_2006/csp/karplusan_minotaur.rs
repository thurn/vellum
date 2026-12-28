// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Minotaur {2}{R}{R}
//! Creature — Minotaur Warrior, 3/3
//!
//! Cumulative upkeep—Flip a coin. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Whenever you win a coin flip, this creature deals 1 damage to any target.
//! Whenever you lose a coin flip, this creature deals 1 damage to any target of an opponent's
//! choice.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FLIP: Effect = flip_coin(you());
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &FLIP,
    limit: UpkeepLimit::None,
}));
static PING: Effect = deal_damage_to_any_target(1);

pub static CARD: CardDef = Printed::KarplusanMinotaur
    .abilities(&[
        Ability::cumulative_upkeep_action(&UPKEEP),
        Ability::triggered(&Trigger::wins_coin_flip(Players::You))
            .target(&TargetSpec::any_target())
            .effect(&PING),
        Ability::triggered(&Trigger::loses_coin_flip(Players::You))
            .target(&TargetSpec::any_target_of_opponents_choice())
            .effect(&PING),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MINOTAUR: &str = Card::KarplusanMinotaur;
    /// From P1's turn 2 to P0's upkeep, where cumulative upkeep waits on the stack.
    const TO_UPKEEP: Action = advance_to(3, TurnStep::Upkeep);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Karplusan Minotaur's lost flip has the opponent choose the target")
            .seed(LOST_SEED)
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[MINOTAUR])
            .actions(&[
                TO_UPKEEP,
                Resolve,
                ME.yes(),
                THEM.targets_player(Player(P0)),
                Resolve,
                ME.life(19),
                THEM.life(20),
            ]),
        Scenario::new("Karplusan Minotaur's controller chooses which opponent chooses")
            .seats(3)
            .seed(LOST_SEED)
            .at(3, P2, TurnStep::PostcombatMain)
            .battlefield(P0, &[MINOTAUR])
            .actions(&[
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.chooses_player(Player(P2)),
                Player(P2).targets_player(Player(P1)),
                Resolve,
                ME.life(20),
                Player(P1).life(19),
                Player(P2).life(20),
            ]),
        Scenario::new("Karplusan Minotaur's won flip has its controller choose the target")
            .seed(WON_SEED)
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[MINOTAUR])
            .actions(&[
                TO_UPKEEP,
                Resolve,
                ME.yes(),
                ME.targets_player(Player(P1)),
                Resolve,
                ME.life(20),
                THEM.life(19),
            ]),
    ];

    const LOST_SEED: u64 = 2;
    const WON_SEED: u64 = 0;
}
