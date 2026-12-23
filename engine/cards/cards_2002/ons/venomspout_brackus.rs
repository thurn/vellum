// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomspout Brackus {6}{G}
//! Creature — Beast, 5/5
//!
//! {1}{G}, {T}: This creature deals 5 damage to target attacking or blocking creature with flying.
//! Morph {3}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 580adb4877aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomspoutBrackus
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{G}{G}")))])
    .card();
