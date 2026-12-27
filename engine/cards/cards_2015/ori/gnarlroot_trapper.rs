// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarlroot Trapper {B}
//! Creature — Elf Druid, 1/1
//!
//! {T}, Pay 1 life: Add {G}. Spend this mana only to cast an Elf creature spell.
//! {T}: Target attacking Elf you control gains deathtouch until end of turn. (Any amount of damage
//! it deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarlrootTrapper
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::Green),
        )
        .spent_only(&ManaRestriction {
            cast: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Elf),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
