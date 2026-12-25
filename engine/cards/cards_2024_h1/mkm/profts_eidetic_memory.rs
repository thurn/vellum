// Generated from the card store by `just card header`: notes go below the end marker.
//! Proft's Eidetic Memory {1}{U}
//! Legendary Enchantment
//!
//! When Proft's Eidetic Memory enters, draw a card.
//! You have no maximum hand size.
//! At the beginning of combat on your turn, if you've drawn more than one card this turn, put X
//! +1/+1 counters on target creature you control, where X is the number of cards you've drawn this
//! turn minus one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAWN: Amount = Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn);

/// "If you've drawn more than one card this turn."
static DREW_TWO: Condition = Condition::Compare(DRAWN, Comparison::MoreThan, Amount::Fixed(1));

pub static CARD: CardDef = Printed::ProftsEideticMemory
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&DREW_TWO)
            .where_x()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Difference(&DRAWN, &Amount::Fixed(1)),
            }),
    ])
    .card();
