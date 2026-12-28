// Generated from the card store by `just card header`: notes go below the end marker.
//! Nivix, Aerie of the Firemind
//! Land
//!
//! {T}: Add {C}.
//! {2}{U}{R}, {T}: Exile the top card of your library. Until your next turn, you may cast it if
//! it's an instant or sorcery spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivixAerieOfTheFiremind
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}{U}{R}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            if_then(
                Condition::CardIs(those(), instant_or_sorcery()),
                &permit_cast(
                    you(),
                    those(),
                    Duration::UntilYourNextTurn,
                    CastTerms::PLAIN,
                ),
            ),
        ])),
    ])
    .card();
