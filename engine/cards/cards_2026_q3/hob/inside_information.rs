// Generated from the card store by `just card header`: notes go below the end marker.
//! Inside Information {X}{B}{B}
//! Sorcery
//!
//! Exile the top X cards of target opponent's library. You may play those cards this turn. If you
//! cast a spell this way, pay life equal to its mana value rather than pay its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsideInformation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            exile(top_of_library_amount(
                &target_player(),
                &Amount::X,
            )),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN
                    .played()
                    .pay_life_mana_value()
                    .worded_this_turn(),
            ),
        ]))])
    .card();
