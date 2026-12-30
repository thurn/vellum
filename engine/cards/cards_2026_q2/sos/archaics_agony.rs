// Generated from the card store by `just card header`: notes go below the end marker.
//! Archaic's Agony {4}{R}
//! Sorcery
//!
//! Converge — Archaic's Agony deals X damage to target creature, where X is the number of colors of
//! mana spent to cast this spell. Exile cards from the top of your library equal to the excess
//! damage dealt to that creature this way. You may play those cards until the end of your next
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchaicsAgony
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .where_x()
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Paid(PaidAmount::ColorsSpent),
            },
            exile(top_of_library_amount(
                &you(),
                &Amount::ExcessDamage(target()),
            )),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
