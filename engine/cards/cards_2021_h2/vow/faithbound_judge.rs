// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithbound Judge {1}{W}{W}
//! Creature — Spirit Soldier, 4/4
//!
//! Defender, flying, vigilance
//! At the beginning of your upkeep, if this creature has two or fewer judgment counters on it, put
//! a judgment counter on it.
//! As long as this creature has three or more judgment counters on it, it can attack as though it
//! didn't have defender.
//! Disturb {5}{W}{W}
//!
//! Sinner's Judgment
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of your upkeep, put a judgment counter on this Aura. Then if there are three or
//! more judgment counters on it, enchanted player loses the game.
//! If Sinner's Judgment would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const JUDGMENT: Amount = Amount::Counters(Objects::This, CounterKind::Judgment);
const THREE_OR_MORE: Condition =
    Condition::Compare(JUDGMENT, Comparison::AtLeast, Amount::Fixed(3));

pub static CARD: CardDef = card_with_shape(
    Card::FaithboundJudge,
    PrintedShape::FaithboundJudge,
    &[
        Printed::FaithboundJudge
            .keywords(
                Keywords::DEFENDER
                    .union(Keywords::FLYING)
                    .union(Keywords::VIGILANCE),
            )
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .only_if(&Condition::Compare(
                        JUDGMENT,
                        Comparison::AtMost,
                        Amount::Fixed(2),
                    ))
                    .effect(&add_counters(this(), CounterKind::Judgment, 1)),
                Ability::rule_change(&attack_despite_defender(Objects::This))
                    .only_if(&THREE_OR_MORE),
            ])
            .casting(&[CastingOption::Disturb(mana("{5}{W}{W}"))]),
        Printed::SinnersJudgment
            .abilities(&[
                Ability::spell().target(&TargetSpec::player()),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        add_counters(this(), CounterKind::Judgment, 1),
                        if_then(THREE_OR_MORE, &lose_game(Players::Enchanted)),
                    ]),
                ),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Sinner's Judgment"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{5}{W}{W}"))]),
    ],
);
