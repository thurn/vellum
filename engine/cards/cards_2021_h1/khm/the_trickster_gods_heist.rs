// Generated from the card store by `just card header`: notes go below the end marker.
//! The Trickster-God's Heist {2}{U}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — You may exchange control of two target creatures.
//! II — You may exchange control of two target nonbasic, noncreature permanents that share a card
//! type.
//! III — Target player loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBASIC_NONCREATURE: Filter = Filter::All(&[
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    Filter::Not(&Filter::Types(Types::CREATURE)),
]);

pub static CARD: CardDef = Printed::TheTricksterGodsHeist
    .abilities(&[
        Ability::chapter(1)
            .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
            .effect(&may(you(), &exchange_control(nth_target(0), nth_target(1)))),
        Ability::chapter(2)
            .targeting(&[
                TargetSpec::permanent(NONBASIC_NONCREATURE),
                TargetSpec::permanent(Filter::All(&[
                    NONBASIC_NONCREATURE,
                    Filter::SharesCardTypeWith(&nth_target(0)),
                ]))
                .distinct(),
            ])
            .effect(&may(you(), &exchange_control(nth_target(0), nth_target(1)))),
        Ability::chapter(3)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 3),
                gain_life(you(), 3),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
