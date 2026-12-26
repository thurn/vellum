// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Gambit {1}{R}{R}
//! Sorcery
//!
//! Cleave {4}{U}{U}{R} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Take an extra turn after this one. During that turn, damage can't be prevented. [At the
//! beginning of that turn's end step, you lose the game.]
//! Exile Alchemist's Gambit.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::ExtraTurn;
use vellum_card::{AbilityIx, KeywordEffect};

static DAMAGE_CANT_BE_PREVENTED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

static TURN_THEN_LOSE: KeywordEffect = KeywordEffect::ExtraTurn(ExtraTurn {
    player: Players::You,
    rule: &DAMAGE_CANT_BE_PREVENTED,
    delayed: Some(AbilityIx::new(2)),
});

static TURN: KeywordEffect = KeywordEffect::ExtraTurn(ExtraTurn {
    player: Players::You,
    rule: &DAMAGE_CANT_BE_PREVENTED,
    delayed: None,
});

pub static CARD: CardDef = Printed::AlchemistsGambit
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            extra_turn_with_rule(&TURN_THEN_LOSE),
            exile(this()),
        ])),
        Ability::spell().effect(&sequence(&[extra_turn_with_rule(&TURN), exile(this())])),
        Ability::triggered(&Trigger::during_extra_turn(TurnStep::End)).effect(&lose_game(you())),
    ])
    .casting(&[CastingOption::cleave(mana("{4}{U}{U}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAMBIT: &str = Card::AlchemistsGambit;
    const BEARS: &str = Prop::GreenCreature;

    /// Bubble Matrix prevents all damage that would be dealt to creatures.
    const BOARD: Scenario = Scenario::setup()
        .interaction(&[Card::BubbleMatrix, Card::Shock])
        .hand(P0, &[GAMBIT, Card::Shock, Card::Shock])
        .battlefield(P1, &[BEARS]);

    pub const SCENARIOS: &[Scenario] = &[
        BOARD
            .titled("Alchemist's Gambit stops prevention in its extra turn, then loses the game")
            .battlefield(
                P0,
                &[
                    Card::BubbleMatrix,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(BEARS),
                Resolve,
                THEM.controls(BEARS, 1),
                ME.casts(GAMBIT),
                Resolve,
                ME.has(Zone::Exile, GAMBIT, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.casts(Card::Shock),
                ME.targets(BEARS),
                Resolve,
                THEM.controls(BEARS, 0),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                wins(THEM),
            ]),
        // Its ruling: "the delayed triggered ability is never created at all". Damage can be
        // prevented again once the extra turn is over.
        BOARD
            .titled("Alchemist's Gambit cast for its cleave cost loses no game")
            .battlefield(
                P0,
                &[
                    Card::BubbleMatrix,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: GAMBIT,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.has(Zone::Exile, GAMBIT, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.casts(Card::Shock),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::End),
                stack(0),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.passes(),
                ME.casts(Card::Shock),
                ME.targets(BEARS),
                THEM.controls(BEARS, 1),
            ]),
    ];
}
