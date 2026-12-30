// Generated from the card store by `just card header`: notes go below the end marker.
//! Gale's Redirection {3}{U}{U}
//! Instant
//!
//! Exile target spell, then roll a d20 and add that spell's mana value.
//! 1—14 | You may cast the exiled card for as long as it remains exiled, and you may spend mana as
//! though it were mana of any color to cast that spell.
//! 15+ | You may cast the exiled card without paying its mana cost for as long as it remains
//! exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may cast the exiled card ... for as long as it remains exiled."
const fn may_cast_it(terms: CastTerms) -> Effect {
    permit_cast(you(), Objects::ExiledThisWay, Duration::Indefinite, terms)
}

pub static CARD: CardDef = Printed::GalesRedirection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            exile(target()),
            Effect::roll_d_plus(
                20,
                Amount::ManaValue(target()),
                &[Effect::result_table(&[
                    row(1, 14, &[may_cast_it(CastTerms::PLAIN.any_color())]),
                    row_up(15, &[may_cast_it(CastTerms::FREE)]),
                ])],
            ),
        ]))])
    .card();
