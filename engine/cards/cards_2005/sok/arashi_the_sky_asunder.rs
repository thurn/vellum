// Generated from the card store by `just card header`: notes go below the end marker.
//! Arashi, the Sky Asunder {3}{G}{G}
//! Legendary Creature — Spirit, 5/5
//!
//! {X}{G}, {T}: Arashi deals X damage to target creature with flying.
//! Channel — {X}{G}{G}, Discard this card: It deals X damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 1b204c626991, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArashiTheSkyAsunder
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            }),
        Ability::channel(mana("{X}{G}{G}")).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::X,
        }),
    ])
    .card();
