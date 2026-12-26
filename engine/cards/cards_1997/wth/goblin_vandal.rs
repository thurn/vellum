// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Vandal {R}
//! Creature — Goblin Rogue, 1/1
//!
//! Whenever this creature attacks and isn't blocked, you may pay {R}. If you do, destroy target
//! artifact defending player controls and this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (unread 0c22d2b3b831, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinVandal
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{R}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    destroy(target()),
                    change_rule(
                        &assigns_combat_damage(Objects::This, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
