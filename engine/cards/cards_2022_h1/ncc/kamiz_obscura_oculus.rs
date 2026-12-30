// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamiz, Obscura Oculus {1}{W}{U}{B}
//! Legendary Creature — Octopus Rogue, 2/4
//!
//! Whenever you attack, target attacking creature can't be blocked this turn. It connives. Then
//! choose another attacking creature with lesser power. That creature gains double strike until end
//! of turn. (To have a creature connive, draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const LESSER_ATTACKER: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Attacking,
    Filter::stat(
        Stat::Power,
        Comparison::LessThan,
        StatValue::Amount(&Amount::Power(target())),
    ),
]));

static EVADE_CONNIVE_AND_STRIKE: Effect = sequence(&[
    change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(target()),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ),
    Effect::Keyword(&KeywordEffect::Connive {
        objects: target(),
        count: Amount::Fixed(1),
    }),
    choose(you(), LESSER_ATTACKER, Prompt::new(Purpose::Choose).most(1)),
    modify(
        those(),
        &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::KamizObscuraOculus
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Attacking,
        ])))
        .effect(&EVADE_CONNIVE_AND_STRIKE)])
    .card();
