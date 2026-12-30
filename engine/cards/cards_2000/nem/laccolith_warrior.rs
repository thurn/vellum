// Generated from the card store by `just card header`: notes go below the end marker.
//! Laccolith Warrior {2}{R}{R}
//! Creature — Beast Warrior, 3/3
//!
//! Whenever this creature becomes blocked, you may have it deal damage equal to its power to target
//! creature. If you do, this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


pub static CARD: CardDef = Printed::LaccolithWarrior
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Power(this()),
                },
            ),
            if_then(
                Condition::Did,
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::Name),
    ])])
    .card();
