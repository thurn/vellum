// Generated from the card store by `just card header`: notes go below the end marker.
//! Dispossess {2}{B}
//! Sorcery
//!
//! Choose an artifact card name. Search target opponent's graveyard, hand, and library for any
//! number of cards with the chosen name and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);

pub static CARD: CardDef = Printed::Dispossess
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_name_among(you(), &ARTIFACT),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::Chosen(ChosenKind::CardName),
                Found::Exile,
            ),
        ]))])
    .card();
