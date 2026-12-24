// Generated from the card store by `just card header`: notes go below the end marker.
//! Impossible Inferno {4}{R}
//! Instant
//!
//! Impossible Inferno deals 6 damage to target creature.
//! Delirium — If there are four or more card types among cards in your graveyard, exile the top
//! card of your library. You may play it until the end of your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::ImpossibleInferno
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            if_then(
                DELIRIUM,
                &sequence(&[
                    exile(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played(),
                    ),
                ]),
            ),
        ]))])
    .card();
