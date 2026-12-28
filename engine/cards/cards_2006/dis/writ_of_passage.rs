// Generated from the card store by `just card header`: notes go below the end marker.
//! Writ of Passage {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, if its power is 2 or less, it can't be blocked this turn.
//! Forecast — {1}{U}, Reveal this card from your hand: Target creature with power 2 or less can't
//! be blocked this turn. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL: Filter = Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]);

pub static CARD: CardDef = Printed::WritOfPassage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::AttachedTo,
        ))
        .only_if(&Condition::Is(Objects::AttachedTo, power_at_most(2)))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::AttachedTo),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::forecast(
            mana("{1}{U}"),
            &TargetSpec::one(TargetKind::Permanent, SMALL),
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
