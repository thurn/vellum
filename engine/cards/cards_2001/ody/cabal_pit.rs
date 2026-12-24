// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Pit
//! Land
//!
//! {T}: Add {B}. This land deals 1 damage to you.
//! Threshold — {B}, {T}, Sacrifice this land: Target creature gets -2/-2 until end of turn.
//! Activate only if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread e2b63466d6ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalPit
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Black)),
                deal_damage_to(you(), 1),
            ]),
        ),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::SACRIFICE]))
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
