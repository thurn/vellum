// Generated from the card store by `just card header`: notes go below the end marker.
//! Geth, Thane of Contracts {1}{B}{B}
//! Legendary Creature — Phyrexian Zombie, 3/4
//!
//! Other creatures you control get -1/-1.
//! {1}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains "If
//! this creature would leave the battlefield, exile it instead of putting it anywhere else."
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GethThaneOfContracts
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::activated(Cost::of(mana("{1}{B}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                exile_instead_if_it_leaves(those()),
            ])),
    ])
    .card();
