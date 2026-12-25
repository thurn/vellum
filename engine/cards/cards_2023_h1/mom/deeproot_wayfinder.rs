// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Wayfinder {1}{G}
//! Creature — Merfolk Scout, 2/3
//!
//! Whenever this creature deals combat damage to a player or battle, surveil 1, then you may return
//! a land card from your graveyard to the battlefield tapped. (To surveil 1, look at the top card
//! of your library. You may put that card into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeeprootWayfinder
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE).effect(&sequence(
            &[
                surveil(you(), 1),
                sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), land()),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&PutOnto {
                        tapped: true,
                        ..onto_battlefield(those())
                    }),
                ]),
            ],
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
