// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Torturer {1}{B}{B}
//! Creature — Human Minion, 1/1
//!
//! {B}, {T}: Target creature gets -1/-1 until end of turn.
//! Threshold — {3}{B}{B}, {T}: Target creature gets -2/-2 until end of turn. Activate only if there
//! are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread ba3ae4e47fea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalTorturer
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{3}{B}{B}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
