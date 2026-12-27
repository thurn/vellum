// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of the Meek {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+2.
//! Equip {2}
//! Whenever a 1/1 creature you control enters, you may return this card from your graveyard to the
//! battlefield, then attach it to that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_ONE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Stat {
        stat: Stat::Power,
        cmp: Comparison::Equal,
        value: StatValue::Number(1),
    },
    Filter::Stat {
        stat: Stat::Toughness,
        cmp: Comparison::Equal,
        value: StatValue::Number(1),
    },
]);

pub static CARD: CardDef = Printed::SwordOfTheMeek
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
        Ability::equip(mana("{2}")),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(ONE_ONE),
        ))
        .in_graveyard()
        .effect(&may(
            you(),
            &sequence(&[
                return_to_battlefield(this()),
                attach(those(), Objects::TriggeredOn),
            ]),
        )),
    ])
    .card();
