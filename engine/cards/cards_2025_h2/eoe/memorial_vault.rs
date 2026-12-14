// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial Vault {3}{R}
//! Artifact
//!
//! {T}, Sacrifice another artifact: Exile the top X cards of your library, where X is one plus the
//! mana value of the sacrificed artifact. You may play those cards this turn.
// End of the generated card header.

use crate::prelude::*;

/// "One plus the mana value of the sacrificed artifact".
const ONE_PLUS_SACRIFICED: Amount =
    Amount::Plus(1, &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)));

pub static CARD: CardDef = Printed::MemorialVault
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
    ]))
    .effect(&sequence(&[
        exile(top_of_library_amount(&you(), &ONE_PLUS_SACRIFICED)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
