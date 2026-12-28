// Generated from the card store by `just card header`: notes go below the end marker.
//! Gurzigost {3}{G}{G}
//! Creature — Beast, 6/8
//!
//! At the beginning of your upkeep, sacrifice this creature unless you put two cards from your
//! graveyard on the bottom of your library.
//! {G}{G}, Discard a card: You may have this creature assign its combat damage this turn as though
//! it weren't blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BOTTOM_TWO: Effect = sequence(&[
    choose_cards_among(you(), graveyard_of(&Players::You), 2),
    put_into_library(those(), LibraryPosition::BottomAnyOrder),
]);

/// With one card in the graveyard the cost can't be paid ([CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub static CARD: CardDef = Printed::Gurzigost
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &sequence(&[
                may(you(), &BOTTOM_TWO),
                if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
            ]),
            &sacrifice(this()),
        )),
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::discard(Filter::Any)])).effect(
            &change_rule(
                &assigns_combat_damage(Objects::This, Assigns::AsThoughUnblocked),
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
