// Generated from the card store by `just card header`: notes go below the end marker.
//! Thwart the Grave {4}{B}{B}
//! Sorcery
//!
//! This spell costs {1} less to cast for each creature in your party. (Your party consists of up to
//! one each of Cleric, Rogue, Warrior, and Wizard.)
//! Return target creature card and up to one target Cleric, Rogue, Warrior, or Wizard creature card
//! from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThwartTheGrave
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Party(Players::You)),
        ))
        .on_the_stack(),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Cleric),
                            Filter::Subtype(Subtype::Rogue),
                            Filter::Subtype(Subtype::Warrior),
                            Filter::Subtype(Subtype::Wizard),
                        ]),
                        yours(),
                    ]),
                ),
            ])
            .effect(&put_onto_battlefield(&PutOnto {
                objects: Objects::And(&target(), &nth_target(1)),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
