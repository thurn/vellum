// Generated from the card store by `just card header`: notes go below the end marker.
//! Oracle's Vault {4}
//! Artifact
//!
//! {2}, {T}: Exile the top card of your library. Until end of turn, you may play that card. Put a
//! brick counter on this artifact.
//! {T}: Exile the top card of your library. Until end of turn, you may play that card without
//! paying its mana cost. Activate only if there are three or more brick counters on this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::OraclesVault
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
            add_counters(this(), CounterKind::Brick, 1),
        ])),
        Ability::activated(Cost::TAP)
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().free(),
                ),
            ]))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Brick),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
