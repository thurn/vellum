// Generated from the card store by `just card header`: notes go below the end marker.
//! Finale of Eternity {X}{B}{B}
//! Sorcery
//!
//! Destroy up to three target creatures with toughness X or less. If X is 10 or more, return all
//! creature cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinaleOfEternity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::stat(Stat::Toughness, Comparison::AtMost, StatValue::X),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(10)),
                &return_to_battlefield(cards_in(Zone::Graveyard, &Players::You, creature())),
            ),
        ]))])
    .card();
