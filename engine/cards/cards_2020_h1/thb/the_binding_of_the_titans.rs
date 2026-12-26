// Generated from the card store by `just card header`: notes go below the end marker.
//! The Binding of the Titans {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Each player mills three cards.
//! II — Exile up to two target cards from graveyards. For each creature card exiled this way, you
//! gain 1 life.
//! III — Return target creature or land card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static EXILED_CREATURES: Objects =
    matching(&Objects::ExiledThisWay, Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::TheBindingOfTheTitans
    .abilities(&[
        Ability::chapter(1).effect(&mill(each_player(), 3)),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&sequence(&[
                exile(target()),
                Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Count(&EXILED_CREATURES),
                },
            ])),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
