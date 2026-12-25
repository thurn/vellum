// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandman, Shifting Scoundrel {1}{G}{G}
//! Legendary Creature — Sand Elemental Villain, */*
//!
//! Sandman's power and toughness are each equal to the number of lands you control.
//! Sandman can't be blocked by creatures with power 2 or less.
//! {3}{G}{G}: Return this card and target land card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandmanShiftingScoundrel
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::activated(Cost::mana(mana("{3}{G}{G}")))
            .in_zones(ZoneSet::GRAVEYARD)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: Objects::And(&this(), &target()),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
