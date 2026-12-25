// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheoldred's Restoration {3}{B}
//! Sorcery
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! Return target creature card from your graveyard to the battlefield. If this spell was kicked,
//! you gain life equal to that card's mana value. Otherwise, you lose that much life.
//! Exile Sheoldred's Restoration.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheoldredsRestoration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_else(
                Condition::Paid(CastingKind::Kicker),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
                &Effect::LoseLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
            ),
            exile(this()),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
