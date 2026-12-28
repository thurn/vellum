// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruxa, Patient Professor {2}{G}{G}
//! Legendary Creature — Bear Druid, 4/4
//!
//! Whenever Ruxa enters or attacks, return target creature card with no abilities from your
//! graveyard to your hand.
//! Creatures you control with no abilities get +1/+1.
//! For each creature you control with no abilities, you may have that creature assign its combat
//! damage as though it weren't blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

const BARE_CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::NoAbilities,
        Filter::Whose(&Players::You),
    ]),
};

pub static CARD: CardDef = Printed::RuxaPatientProfessor
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::NoAbilities,
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::static_ability(&LayerSpec {
            affected: BARE_CREATURES,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            BARE_CREATURES,
            Assigns::AsThoughUnblocked,
        )),
    ])
    .card();
