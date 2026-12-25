// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Flail {R}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Equip {1}
//! Craft with artifact {3}{R}{R} ({3}{R}{R}, Exile this artifact, Exile another artifact you
//! control or an artifact card from your graveyard: Return this card transformed under its owner's
//! control. Craft only as a sorcery.)
//!
//! Dire Blunderbuss
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and has "Whenever this creature attacks, you may sacrifice an
//! artifact other than Dire Blunderbuss. When you do, this creature deals damage equal to its power
//! to target creature."
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DireFlail,
    PrintedShape::DireFlail,
    &[
        Printed::DireFlail.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(2, 0)],
            }),
            Ability::equip(mana("{1}")),
            Ability::craft(Cost::of(
                mana("{3}{R}{R}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::DireBlunderbuss
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::ModifyPt(3, 0), Modification::grant(0)],
                }),
                Ability::equip(mana("{1}")),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(&TargetSpec::creature())
                    .effect(&Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Power(Objects::This),
                    }),
            ])
            .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_chosen(
                        you(),
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Not(&Filter::OneOf(&granter())),
                        ]),
                        1,
                    ),
                ),
                reflexive(Condition::Did, 2),
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
