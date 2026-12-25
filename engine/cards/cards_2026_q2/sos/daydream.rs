// Generated from the card store by `just card header`: notes go below the end marker.
//! Daydream {W}
//! Sorcery
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control with a +1/+1 counter on it.
//! Flashback {2}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread b6a74bedb8be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::Daydream
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                ..onto_battlefield(those())
            }),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{W}"),
        parts: &[],
    }])
    .card();
