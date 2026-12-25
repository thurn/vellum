// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribute to Urborg {1}{B}
//! Instant
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! Target creature gets -2/-2 until end of turn. If this spell was kicked, that creature gets an
//! additional -1/-1 until end of turn for each instant and sorcery card in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TributeToUrborg
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    target(),
                    &[Modification::minus_pt_by(
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                        )),
                        &Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                        )),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
