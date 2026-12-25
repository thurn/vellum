// Generated from the card store by `just card header`: notes go below the end marker.
//! Locutus, the One Who Speaks {W}{B}
//! Legendary Artifact Creature — Borg, 1/1
//!
//! Artifact creatures you control get +1/+1.
//! {W}{B}, Discard this card: It deals 2 damage to target creature. You gain 2 life.
// End of the generated card header.
// Provisional (unread 04523b2e8fc8, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocutusTheOneWhoSpeaks
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{W}{B}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
