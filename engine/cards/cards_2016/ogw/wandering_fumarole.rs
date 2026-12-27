// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Fumarole
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
//! {2}{U}{R}: Until end of turn, this land becomes a 1/4 blue and red Elemental creature with "{0}:
//! Switch this creature's power and toughness until end of turn." It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingFumarole
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{U}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(4)),
                Modification::SetColors(Colors::BLUE.union(Colors::RED)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .grants(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
