// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawning Pool
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {1}{B}: This land becomes a 1/1 black Skeleton creature with "{B}: Regenerate this creature"
//! until end of turn. It's still a land. (If it regenerates, the next time it would be destroyed
//! this turn, instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpawningPool
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLACK),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Skeleton),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
