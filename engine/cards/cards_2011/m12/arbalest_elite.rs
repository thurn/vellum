// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbalest Elite {2}{W}{W}
//! Creature — Human Archer, 2/3
//!
//! {2}{W}, {T}: This creature deals 3 damage to target attacking or blocking creature. This
//! creature doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (unread fe64002b136c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArbalestElite
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                skip_next_untap(this()),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
