// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraven's Last Hunt {3}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Mill five cards. When you do, this Saga deals damage equal to the greatest power among
//! creature cards in your graveyard to target creature.
//! II — Target creature you control gets +2/+2 until end of turn.
//! III — Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KravensLastHunt
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[mill(you(), 5), reflexive_always(1)])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Greatest(
                    Stat::Power,
                    &cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::CREATURE),
                    ),
                ),
            }),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::chapter(3)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
