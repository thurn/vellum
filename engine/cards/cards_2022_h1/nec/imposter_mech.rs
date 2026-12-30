// Generated from the card store by `just card header`: notes go below the end marker.
//! Imposter Mech {1}{U}
//! Artifact — Vehicle, 3/1
//!
//! You may have this Vehicle enter as a copy of a creature an opponent controls, except it's a
//! Vehicle artifact with crew 3 and it loses all other card types.
//! Crew 3
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImposterMech
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copy(
            &Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            Some(ExceptIx::new(0)),
        )),
        Ability::crew(3),
    ])
    // "It loses all other card types" leaves only those subtypes that artifacts have.
    .excepts(&[CopyException(&[
        CopyChange::SetCardTypes(Types::ARTIFACT),
        CopyChange::AddSubtype(Subtype::Vehicle),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::crew(3)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MECH: &str = Card::ImposterMech;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // It is a Vehicle of the Giant's size that only the exception's crew 3 animates.
        Scenario::new("the Mech copies an opposing Giant and keeps crew 3")
            .interaction(&[GIANT])
            .battlefield(P0, &[GIANT, Card::Island, Card::Island])
            .battlefield(P1, &[GIANT])
            .hand(P0, &[MECH])
            .actions(&[
                ME.casts(MECH),
                Resolve,
                ME.picks_up_to(GIANT),
                ME.controls(GIANT, 2),
                ME.activates_granted(GIANT, 0),
            ]),
    ];
}
