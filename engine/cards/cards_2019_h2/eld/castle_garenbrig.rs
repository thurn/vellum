// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Garenbrig
//! Land
//!
//! This land enters tapped unless you control a Forest.
//! {T}: Add {G}.
//! {2}{G}{G}, {T}: Add six {G}. Spend this mana only to cast creature spells or activate abilities
//! of creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static CREATURES_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::CREATURE),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&Filter::Types(Types::CREATURE)),
    rider: None,
};

pub static CARD: CardDef = Printed::CastleGarenbrig
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Forest),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::mana_of(
            Cost::of(mana("{2}{G}{G}"), &[CostPart::TAP]),
            &[
                Term::counted(ManaColor::Green, Amount::Fixed(3)),
                Term::counted(ManaColor::Green, Amount::Fixed(3)),
            ],
        )
        .spent_only(&CREATURES_ONLY),
    ])
    .card();
