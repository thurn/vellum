// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Seraph {4}{W}{U}{B}
//! Creature — Angel Rogue, 4/4
//!
//! Flying
//! When this creature enters, you gain 3 life.
//! {2}, Exile this card from your hand: Target land gains "{T}: Add {W}, {U}, or {B}" until this
//! card is cast from exile. You may cast this card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteredSeraph
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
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
        colors: 0b0_0111,
        amount: 1,
    })])
    .card();
