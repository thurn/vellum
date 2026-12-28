// Generated from the card store by `just card header`: notes go below the end marker.
//! Chainer, Dementia Master {3}{B}{B}
//! Legendary Creature — Human Minion, 3/3
//!
//! All Nightmares get +1/+1.
//! {B}{B}{B}, Pay 3 life: Put target creature card from a graveyard onto the battlefield under your
//! control. That creature is black and is a Nightmare in addition to its other creature types.
//! When Chainer leaves the battlefield, exile all Nightmares.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NIGHTMARES: Objects = permanents(Filter::Subtype(Subtype::Nightmare));

pub static CARD: CardDef = Printed::ChainerDementiaMaster
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: NIGHTMARES,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::Life(3)]))
            .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
            .effect(&put_onto_battlefield(&PutOnto {
                changed: &[
                    Modification::SetColors(Colors::BLACK),
                    Modification::AddSubtype(Subtype::Nightmare),
                ],
                ..onto_battlefield_under(target(), you())
            })),
        Ability::triggered(&Trigger::LEAVES).effect(&exile(NIGHTMARES)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAINER: &str = Card::ChainerDementiaMaster;

    pub const SCENARIOS: &[Scenario] = &[
        // A green 2/2 from the opponent's graveyard is a black Nightmare 3/3, and goes when
        // Chainer does.
        Scenario::new("Chainer returns a green creature as a black Nightmare")
            .battlefield(P0, &[CHAINER, Card::Swamp, Card::Swamp, Card::Swamp])
            .graveyard(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(CHAINER, 1),
                Resolve,
                ME.colored(Zone::Battlefield, Prop::GreenCreature, Colors::BLACK),
                ME.has_subtype(Prop::GreenCreature, Subtype::Nightmare, true),
                ME.pt(Prop::GreenCreature, 3, 3),
                ME.life(17),
            ]),
    ];
}
