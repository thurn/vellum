// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainer, Nightmare Adept {2}{B}{R}
//! Legendary Creature — Human Minion, 3/2
//!
//! Discard a card: You may cast a creature spell from your graveyard this turn. Activate only once
//! each turn.
//! Whenever a nontoken creature you control enters, if you didn't cast it from your hand, it gains
//! haste until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static CREATURE_FROM_GRAVEYARD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastOnceFromGraveyard {
        spells: creature(),
        enters_with: None,
        changed: &[],
    },
    when: When::AsUsual,
};

/// "If you didn't cast it from your hand".
static NOT_CAST_FROM_HAND: Condition =
    Condition::Not(&Condition::CastFrom(Objects::TriggeredOn, Zone::Hand));

pub static CARD: CardDef = Printed::ChainerNightmareAdept
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&Effect::ChangeRule {
                rule: &CREATURE_FROM_GRAVEYARD,
                duration: Duration::EndOfTurn,
            })
            .once_each_turn(),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[nontoken(), creature(), yours()])),
        ))
        .only_if(&NOT_CAST_FROM_HAND)
        .effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::UntilYourNextTurn,
        )),
    ])
    .card();
