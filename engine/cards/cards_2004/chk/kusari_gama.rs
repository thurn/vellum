// Generated from the card store by `just card header`: notes go below the end marker.
//! Kusari-Gama {3}
//! Artifact — Equipment
//!
//! Equipped creature has "{2}: This creature gets +1/+0 until end of turn."
//! Whenever equipped creature deals damage to a blocking creature, this Equipment deals that much
//! damage to each other creature defending player controls.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const OTHERS: Objects = permanents_controlled_by(
    &Players::ControllerOf(that_card()),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::OneOf(&that_card())),
    ]),
);

pub static CARD: CardDef = Printed::KusariGama
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Permanent(&Filter::All(&[creature(), Filter::Blocking])),
        ))
        .effect(&damage_from(
            this(),
            &Recipients::Permanents(OTHERS),
            Amount::Carried,
        )),
        Ability::equip(mana("{3}")),
    ])
    .grants(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
