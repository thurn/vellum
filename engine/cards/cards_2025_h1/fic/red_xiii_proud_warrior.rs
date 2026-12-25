// Generated from the card store by `just card header`: notes go below the end marker.
//! Red XIII, Proud Warrior {1}{R}{G}
//! Legendary Creature — Beast Warrior, 3/3
//!
//! Vigilance, trample
//! Other modified creatures you control have vigilance and trample. (Equipment, Auras you control,
//! and counters are modifications.)
//! Cosmo Memory — When Red XIII enters, return target Aura or Equipment card from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (unread f7d776b2beb1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedXiiiProudWarrior
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::TRAMPLE),
            )],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Cosmo Memory")])
    .card();
