// Generated from the card store by `just card header`: notes go below the end marker.
//! Toralf, God of Fury {2}{R}{R}
//! Legendary Creature — God, 5/4
//!
//! Trample
//! Whenever a creature or planeswalker an opponent controls is dealt excess noncombat damage,
//! Toralf deals damage equal to the excess to any target other than that permanent.
//!
//! Toralf's Hammer {1}{R}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has "{1}{R}, {T}, Unattach Toralf's Hammer: It deals 3 damage to any target.
//! Return Toralf's Hammer to its owner's hand."
//! Equipped creature gets +3/+0 as long as it's legendary.
//! Equip {1}{R}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "A creature or planeswalker an opponent controls is dealt excess noncombat damage".
const EXCESS: Trigger = Trigger::a_creature_dealt_excess_noncombat_damage(Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = card_with_shape(
    Card::ToralfGodOfFury,
    PrintedShape::ToralfGodOfFury,
    &[
        Printed::ToralfGodOfFury
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::triggered(&EXCESS)
                .target(&TargetSpec::any_target().other_than_that())
                .effect(&Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Carried,
                })]),
        Printed::ToralfsHammer
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: Some(Condition::Is(
                        Objects::AttachedTo,
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    )),
                    modifications: &[Modification::ModifyPt(3, 0)],
                }),
                Ability::equip(mana("{1}{R}")),
            ])
            .grants(&[Ability::activated(Cost::of(
                mana("{1}{R}"),
                &[CostPart::TAP, CostPart::unattach_granter()],
            ))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                damage_from(
                    granter(),
                    &Recipients::target(SpecIx::new(0)),
                    Amount::Fixed(3),
                ),
                return_to_hand(granter()),
            ]))]),
    ],
);
