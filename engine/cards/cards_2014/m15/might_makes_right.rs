// Generated from the card store by `just card header`: notes go below the end marker.
//! Might Makes Right {5}{R}
//! Enchantment
//!
//! At the beginning of combat on your turn, if you control each creature on the battlefield with
//! the greatest power, gain control of target creature an opponent controls until end of turn.
//! Untap that creature. It gains haste until end of turn. (It can attack and {T} this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature an opponent controls": of every other player in a game of more than two.
const THEIRS: Filter = Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]);

/// The creatures "you control each" leaves out. It is [`THEIRS`], said as the condition says it.
const NOT_YOURS: Filter = Filter::All(&[creature(), Filter::Not(&yours())]);

/// "You control each creature on the battlefield with the greatest power": your greatest power
/// is more than that of every creature you don't control, so a tie between your own creatures
/// counts and a tie with another player's does not. The presence checks keep the 0 that
/// [`Amount::Greatest`] reads with no creature from being compared with a negative power.
const MIGHT: Condition = Condition::All(&[
    exists(&permanents(creature_you_control())),
    Condition::Any(&[
        Condition::Compare(
            Amount::Count(&permanents(NOT_YOURS)),
            Comparison::Equal,
            Amount::Fixed(0),
        ),
        Condition::Compare(
            Amount::Greatest(Stat::Power, &permanents(creature_you_control())),
            Comparison::MoreThan,
            Amount::Greatest(Stat::Power, &permanents(NOT_YOURS)),
        ),
    ]),
]);

const COMBAT: Trigger = Trigger::step(TurnStep::BeginningOfCombat, Players::You);

pub static CARD: CardDef = Printed::MightMakesRight
    .abilities(&[Ability::triggered(&COMBAT)
        .only_if(&MIGHT)
        .target(&TargetSpec::permanent(THEIRS))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIGHT: &str = Card::MightMakesRight;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const WURM: &str = Card::CrawWurm;
    /// A -1/3.
    const RUMBLER: &str = Card::CharRumbler;
    /// A 0/8.
    const WALL: &str = Card::WallOfStone;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a tie among your creatures takes the target, untapped and hasty")
            .permanents(P0, &[Permanent::new(MIGHT), Permanent::new(GIANT)])
            .battlefield(P0, &[GIANT])
            .permanents(P1, &[Permanent::new(BEARS).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.controls(BEARS, 1),
                ME.tapped(BEARS, 0),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                advance_to(2, TurnStep::Upkeep),
                THEM.controls(BEARS, 1),
            ]),
        Scenario::new("a tie with an opponent's creature triggers nothing")
            .battlefield(P0, &[MIGHT, GIANT])
            .battlefield(P1, &[GIANT, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(0),
                ME.controls(BEARS, 0),
            ]),
        Scenario::new("with no creature of yours a negative power is not beaten")
            .interaction(&[RUMBLER])
            .battlefield(P0, &[MIGHT])
            .battlefield(P1, &[RUMBLER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(0),
                ME.controls(RUMBLER, 0),
            ]),
        // Disfigure makes the opponent's 0/8 Wall -2/6.
        Scenario::new("a power of -1 is greater than one of -2")
            .interaction(&[RUMBLER, WALL, Card::Disfigure])
            .battlefield(P0, &[MIGHT, RUMBLER, Card::Swamp])
            .battlefield(P1, &[WALL])
            .hand(P0, &[Card::Disfigure])
            .actions(&[
                ME.casts(Card::Disfigure),
                ME.targets(WALL),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.controls(WALL, 1),
            ]),
        Scenario::new("a greatest creature removed in response stops the ability")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[MIGHT, WURM])
            .battlefield(P1, &[GIANT, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::Murder])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(1),
                ME.passes(),
                THEM.casts(Card::Murder),
                THEM.targets(WURM),
                Resolve,
                ME.controls(GIANT, 0),
            ]),
        Scenario::new("a borrowed creature's power counts as yours")
            .interaction(&[Card::ActOfTreason])
            .battlefield(P0, &[MIGHT, Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::ActOfTreason])
            .battlefield(P1, &[WURM, BEARS])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(WURM),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.controls(WURM, 1),
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("a third player's greatest creature stops the trigger")
            .seats(3)
            .battlefield(P0, &[MIGHT, GIANT])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[WURM])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                stack(0),
                ME.controls(BEARS, 0),
            ]),
        Scenario::new("a creature taken from one opponent can attack another")
            .seats(3)
            .battlefield(P0, &[MIGHT, WURM])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[GIANT])
            .actions(&[
                ME.targets(BEARS),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                ME.done_attacking(),
            ]),
        Scenario::new("two of them take two creatures")
            .battlefield(P0, &[MIGHT, MIGHT, WURM])
            .battlefield(P1, &[BEARS, GIANT])
            .actions(&[
                ME.targets(BEARS),
                ME.targets(GIANT),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                ME.controls(GIANT, 1),
            ]),
    ];
}
