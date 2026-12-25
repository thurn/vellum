// Generated from the card store by `just card header`: notes go below the end marker.
//! Bill the Pony {3}{W}
//! Legendary Creature — Horse, 1/4
//!
//! When Bill the Pony enters, create two Food tokens. (They're artifacts with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
//! Sacrifice a Food: Until end of turn, target creature you control assigns combat damage equal to
//! its toughness rather than its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static BY_TOUGHNESS: RuleChange = assigns_combat_damage(target(), Assigns::Toughness);

pub static CARD: CardDef = Printed::BillThePony
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Food,
        ))]))
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&change_rule(&BY_TOUGHNESS, Duration::EndOfTurn)),
    ])
    .card()
    .creating(&[&FOOD]);
