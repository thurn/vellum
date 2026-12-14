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

    const VAULT: &str = Card::MemorialVault;

    pub const SCENARIOS: &[Scenario] = &[
        // Arcane Signet's mana value is 2, so three cards are exiled, and a land among them
        // can be played this turn.
        Scenario::new("Memorial Vault sacrificing a mana value 2 artifact exiles three to play")
            .interaction(&[Card::ArcaneSignet])
            .battlefield(P0, &[VAULT, Card::ArcaneSignet])
            .library(
                P0,
                &[Card::Forest, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.activates(VAULT, 0),
                Resolve,
                ME.has_cards(Zone::Exile, 3),
                ME.has_cards(Zone::Library, 1),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        // Ornithopter's mana value is 0: one card.
        Scenario::new("Memorial Vault sacrificing a mana value 0 artifact exiles one")
            .battlefield(P0, &[VAULT, Prop::ColorlessCreature])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.activates(VAULT, 0),
                Resolve,
                ME.has_cards(Zone::Exile, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
    ];
}
