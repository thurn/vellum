// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomik, Wielder of Law {1}{W}{B}
//! Legendary Creature — Human Advisor, 2/4
//!
//! Affinity for planeswalkers (This spell costs {1} less to cast for each planeswalker you
//! control.)
//! Flying, vigilance
//! Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you
//! and/or planeswalkers you control, that opponent loses 3 life and you draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If two or more of those creatures are attacking you and/or planeswalkers you control": of the
/// creatures declared as attackers, those that still are as it resolves.
static TWO_ATTACK_YOU: Condition = Condition::Compare(
    Amount::Count(&Objects::Matching(
        &Objects::Carried,
        Filter::AttackingYouOrYourPlaneswalkers,
    )),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::TomikWielderOfLaw
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()])),
        ))),
        Ability::triggered(&Trigger::attack_with(
            Players::EachOpponent,
            creature(),
            Declared::at_least(1),
        ))
        .only_if(&TWO_ATTACK_YOU)
        .effect(&sequence(&[lose_life(that_player(), 3), draw(you(), 1)])),
    ])
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();
