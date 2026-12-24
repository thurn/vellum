// Generated from the card store by `just card header`: notes go below the end marker.
//! Rank Officer {3}{B}
//! Creature — Zombie Soldier, 3/1
//!
//! When this creature enters, you may discard a card. If you do, create a 2/2 black Zombie creature
//! token.
//! {1}{B}, {T}, Exile a creature card from your graveyard: Each opponent loses 2 life.
// End of the generated card header.
// Provisional (unread cf52e5aa998e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rank Officer
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::RankOfficer
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &create_tokens(you(), &ZOMBIE, 1)),
        ])),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[
                CostPart::TAP,
                CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
            ],
        ))
        .effect(&lose_life(each_opponent(), 2)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
