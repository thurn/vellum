// Generated from the card store by `just card header`: notes go below the end marker.
//! Human Torch, Johnny Storm {2}{R}
//! Legendary Creature — Human Hero, 2/2
//!
//! Flying
//! Whenever you draw a card, if you control another Hero, Human Torch deals 1 damage to target
//! opponent.
//! Power-up — {6}{R}: Put three +1/+1 counters on Human Torch. (Activate each power-up ability only
//! once. Reduce the cost by his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HumanTorchJohnnyStorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Hero),
                        Filter::Whose(&Players::You),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 1)),
        Ability::activated(Cost::mana(mana("{6}{R}")))
            .power_up()
            .effect(&add_counters(this(), CounterKind::PlusOne, 3)),
    ])
    .card();
