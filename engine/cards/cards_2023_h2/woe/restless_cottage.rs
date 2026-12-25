// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Cottage
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
//! {2}{B}{G}: This land becomes a 4/4 black and green Horror creature until end of turn. It's still
//! a land.
//! Whenever this land attacks, create a Food token and exile up to one target card from a
//! graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::RestlessCottage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{B}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::BLACK.union(Colors::GREEN)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Horror),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&sequence(&[
                create_tokens(you(), &FOOD, 1),
                exile(target()),
            ])),
    ])
    .wordings(&[
        Wording::of(2).refers(&[(1, Reference::It)]),
        Wording::of(3).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&FOOD]);
