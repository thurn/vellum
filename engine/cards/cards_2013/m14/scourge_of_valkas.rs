// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Valkas {2}{R}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever this creature or another Dragon you control enters, it deals X damage to any target,
//! where X is the number of Dragons you control.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 04997af1fd9f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ScourgeOfValkas
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .where_x()
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                that_card(),
                &Recipients::target(SpecIx::new(0)),
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Dragon),
                    Filter::Whose(&Players::You),
                ]))),
            )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
