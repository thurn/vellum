// Generated from the card store by `just card header`: notes go below the end marker.
//! Kardur's Vicious Return {2}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You may sacrifice a creature. When you do, this Saga deals 3 damage to any target.
//! II — Each player discards a card.
//! III — Return target creature card from your graveyard to the battlefield. Put a +1/+1 counter on
//! it. It gains haste until your next turn.
// End of the generated card header.
// Provisional (unread d5547376ae10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KardursViciousReturn
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::chapter(2).effect(&discard(each_player(), 1)),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                add_counters(those(), CounterKind::PlusOne, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::UntilYourNextTurn,
                ),
            ])),
    ])
    .card();
