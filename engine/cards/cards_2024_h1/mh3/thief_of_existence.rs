// Generated from the card store by `just card header`: notes go below the end marker.
//! Thief of Existence {1}{C}{G}
//! Creature — Eldrazi, 3/4
//!
//! Devoid (This card has no color.)
//! When you cast this spell, exile up to one target noncreature, nonland permanent an opponent
//! controls with mana value 4 or less. If you do, Thief of Existence gains "When this creature
//! leaves the battlefield, target opponent draws a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Noncreature, nonland permanent an opponent controls with mana value 4 or less".
const PREY: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
    Filter::Whose(&Players::EachOpponent),
    mana_value_at_most(4),
]);

pub static CARD: CardDef = Printed::ThiefOfExistence
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::permanent(PREY).optional())
        .effect(&sequence(&[
            exile(target()),
            if_then(
                if_you_do(),
                &modify(this(), &[Modification::grant(0)], Duration::Indefinite),
            ),
        ]))])
    .grants(&[Ability::triggered(&Trigger::LEAVES)
        .target(&TargetSpec::opponent())
        .effect(&draw(target_player(), 1))])
    .card();
