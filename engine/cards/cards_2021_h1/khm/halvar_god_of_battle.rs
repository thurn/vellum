// Generated from the card store by `just card header`: notes go below the end marker.
//! Halvar, God of Battle {2}{W}{W}
//! Legendary Creature — God, 4/4
//!
//! Creatures you control that are enchanted or equipped have double strike.
//! At the beginning of each combat, you may attach target Aura or Equipment attached to a creature
//! you control to target creature you control.
//!
//! Sword of the Realms {1}{W}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +2/+0 and has vigilance.
//! Whenever equipped creature dies, return it to its owner's hand.
//! Equip {1}{W}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Aura or Equipment attached to a creature you control".
const ATTACHMENT: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::AttachedTo(&permanents(creature_you_control())),
]);

pub static CARD: CardDef = card_with_shape(
    Card::HalvarGodOfBattle,
    PrintedShape::HalvarGodOfBattle,
    &[
        Printed::HalvarGodOfBattle.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]),
                ])),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            }),
            Ability::triggered(&Trigger::step(
                TurnStep::BeginningOfCombat,
                Players::EachPlayer,
            ))
            .targeting(&[
                TargetSpec::permanent(ATTACHMENT),
                TargetSpec::permanent(creature_you_control()),
            ])
            .effect(&may(you(), &attach(target(), nth_target(1)))),
        ]),
        Printed::SwordOfTheRealms.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
            }),
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::Dies,
                        vellum_card::Subject::AttachedTo,
                    )
                },
            )
            .effect(&return_to_hand(that_card())),
            Ability::equip(mana("{1}{W}")),
        ]),
    ],
);
