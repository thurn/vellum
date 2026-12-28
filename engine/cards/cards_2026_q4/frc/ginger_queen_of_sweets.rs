// Generated from the card store by `just card header`: notes go below the end marker.
//! Ginger, Queen of Sweets {6}
//! Legendary Artifact Creature — Food Noble, 6/4
//!
//! When Ginger enters, you become the monarch.
//! {2}, {T}, Sacrifice Ginger: You gain 6 life.
//! At the beginning of each upkeep, if you're the monarch, create a Gingerbrute token. (It's a {1}
//! 1/1 Food Golem artifact creature with haste, "{1}: This token can't be blocked this turn except
//! by creatures with haste," and "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A copy of the card Gingerbrute, mana cost and all.
static GINGERBRUTE: CardDef = Token::Gingerbrute
    .named_only()
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&change_rule(
            &blocked_by(
                this(),
                BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::HASTE)),
            ),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();

pub static CARD: CardDef = Printed::GingerQueenOfSweets
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 6)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&create_tokens(you(), &GINGERBRUTE, 1)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH, &GINGERBRUTE]);
