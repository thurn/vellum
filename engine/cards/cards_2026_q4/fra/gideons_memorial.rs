// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Memorial {1}{W}
//! Legendary Artifact
//!
//! Creature tokens you control get +1/+0 and have vigilance.
//! {T}: Add one mana of any color. Spend this mana only to cast a planeswalker spell.
//! {1}{W}, Discard this card: It deals 4 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 3490e71c1d3c, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonsMemorial
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::PLANESWALKER),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
