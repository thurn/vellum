// Generated from the card store by `just card header`: notes go below the end marker.
//! Lim-Dûl's Paladin {2}{B}{R}
//! Creature — Human Knight, 0/3
//!
//! Trample
//! At the beginning of your upkeep, you may discard a card. If you don't, sacrifice this creature
//! and draw a card.
//! Whenever this creature becomes blocked, it gets +6/+3 until end of turn.
//! Whenever this creature attacks and isn't blocked, it assigns no combat damage this turn and
//! defending player loses 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LimDulsPaladin
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[sacrifice(this()), draw(you(), 1)]),
            ),
        ])),
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(6, 3)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            change_rule(
                &assigns_combat_damage(Objects::This, Assigns::Nothing),
                Duration::EndOfTurn,
            ),
            lose_life(defending_player(), 4),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Stop, Join::And]),
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
