// Generated from the card store by `just card header`: notes go below the end marker.
//! Masked Bandits {3}{B}{R}{G}
//! Creature — Raccoon Rogue, 5/5
//!
//! Vigilance
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {2}, Exile this card from your hand: Target land gains "{T}: Add {B}, {R}, or {G}" until this
//! card is cast from exile. You may cast this card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskedBandits
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::EXILE]))
            .in_hand()
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::grant(0)],
                    Duration::UntilThisCardCastFromExile,
                ),
                permit_cast(
                    you(),
                    Objects::ThisIn(Zone::Exile),
                    Duration::Indefinite,
                    CastTerms::PLAIN,
                ),
            ])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet {
        colors: 0b1_1100,
        amount: 1,
    })])
    .card();
