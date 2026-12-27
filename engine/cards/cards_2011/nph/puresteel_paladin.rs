// Generated from the card store by `just card header`: notes go below the end marker.
//! Puresteel Paladin {W}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever an Equipment you control enters, you may draw a card.
//! Metalcraft — Equipment you control have equip {0} as long as you control three or more
//! artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
]);

const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(EQUIPMENT),
);

pub static CARD: CardDef = Printed::PuresteelPaladin
    .abilities(&[
        Ability::triggered(&ENTERS).effect(&may(you(), &draw(you(), 1))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(EQUIPMENT),
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::equip(mana("{0}"))])
    .card();
