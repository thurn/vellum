// Generated from the card store by `just card header`: notes go below the end marker.
//! Legion's Initiative {R}{W}
//! Enchantment
//!
//! Red creatures you control get +1/+0.
//! White creatures you control get +0/+1.
//! {R}{W}, Exile this enchantment: Exile all creatures you control. At the beginning of the next
//! combat, return those cards to the battlefield under their owner's control and those creatures
//! gain haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED_YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Colors(Colors::RED),
]));
const WHITE_YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Colors(Colors::WHITE),
]));

pub static CARD: CardDef = Printed::LegionsInitiative
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: RED_YOURS,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: WHITE_YOURS,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::activated(Cost::of(mana("{R}{W}"), &[CostPart::EXILE])).effect(&sequence(&[
            exile(permanents(creature_you_control())),
            delay_with(3, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer).next())
            .effect(&sequence(&[
                return_to_battlefield(carried_object()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
