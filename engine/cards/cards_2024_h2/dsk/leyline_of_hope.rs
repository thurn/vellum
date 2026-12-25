// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Hope {2}{W}{W}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! If you would gain life, you gain that much life plus 1 instead.
//! As long as you have at least 7 life more than your starting life total, creatures you control
//! get +2/+2.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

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

pub static CARD: CardDef = Printed::LeylineOfHope
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Plus(7, &Amount::StartingLife(Players::You)),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LEYLINE: &str = Card::LeylineOfHope;
    const BEARS: &str = Card::GrizzlyBears;

    const PASSAGE: &str = Card::WhitesunsPassage;
    const FOREST: &str = Card::Forest;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // Whitesun's Passage gains 5, and each Leyline adds 1, so 20 life becomes 27. Each then
        // gives its +2/+2.
        Scenario::new("two Leylines of Hope add 2 to a life gain that reaches 27")
            .interaction(&[PASSAGE])
            .battlefield(P0, &[LEYLINE, LEYLINE, BEARS, PLAINS, PLAINS])
            .hand(P0, &[PASSAGE])
            .actions(&[
                ME.pt(BEARS, 2, 2),
                ME.casts(PASSAGE),
                Resolve,
                ME.life(27),
                ME.pt(BEARS, 6, 6),
            ]),
        // "If you would gain life": an opponent gains the 5 alone.
        Scenario::new("Leyline of Hope adds nothing to an opponent's life gain")
            .interaction(&[PASSAGE])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[LEYLINE])
            .battlefield(P1, &[PLAINS, PLAINS])
            .hand(P1, &[PASSAGE])
            .actions(&[THEM.casts(PASSAGE), Resolve, THEM.life(25)]),
        Scenario::new("a Leyline of Hope in the opening hand begins on the battlefield")
            .pregame(P1)
            .library(
                P0,
                &[
                    LEYLINE, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ],
            )
            .library(P1, &[FOREST; 8])
            .actions(&[
                Action::answer(P1, DecisionKind::KeepOrMulligan, Pick::Keep),
                Action::answer(P0, DecisionKind::KeepOrMulligan, Pick::Keep),
                ME.picks_up_to(LEYLINE),
                ME.controls(LEYLINE, 1),
                ME.has(Zone::Hand, LEYLINE, 0),
            ]),
        // "at least 7 life more": 26 life is one short, and 27 is enough.
        Scenario::new("Leyline of Hope gives no bonus at 26 life")
            .life(P0, 26)
            .battlefield(P0, &[LEYLINE, BEARS])
            .actions(&[ME.pt(BEARS, 2, 2)]),
        Scenario::new("Leyline of Hope gives creatures you control alone +2/+2 at 27 life")
            .life(P0, 27)
            .life(P1, 27)
            .battlefield(P0, &[LEYLINE, BEARS])
            .battlefield(P1, &[BEARS])
            .actions(&[ME.pt(BEARS, 4, 4), THEM.pt(BEARS, 2, 2)]),
    ];
}
