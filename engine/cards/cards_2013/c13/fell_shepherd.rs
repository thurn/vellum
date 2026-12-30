// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell Shepherd {5}{B}{B}
//! Creature — Avatar, 8/6
//!
//! Whenever this creature deals combat damage to a player, you may return to your hand all creature
//! cards that were put into your graveyard from the battlefield this turn.
//! {B}, Sacrifice another creature: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FellShepherd
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may(
            you(),
            &return_to_hand(cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            )),
        )),
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
