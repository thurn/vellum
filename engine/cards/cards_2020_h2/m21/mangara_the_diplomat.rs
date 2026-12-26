// Generated from the card store by `just card header`: notes go below the end marker.
//! Mangara, the Diplomat {3}{W}
//! Legendary Creature — Human Cleric, 2/4
//!
//! Lifelink
//! Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you
//! and/or planeswalkers you control, draw a card.
//! Whenever an opponent casts their second spell each turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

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

pub static CARD: CardDef = Printed::MangaraTheDiplomat
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::EachOpponent,
            creature(),
            Declared::at_least(1),
        ))
        .only_if(&TWO_ATTACK_YOU)
        .effect(&draw(you(), 1)),
        Ability::triggered(
            &Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
