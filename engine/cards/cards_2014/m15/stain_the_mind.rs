// Generated from the card store by `just card header`: notes go below the end marker.
//! Stain the Mind {4}{B}
//! Sorcery
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Choose a nonland card name. Search target player's graveyard, hand, and library for any number
//! of cards with that name and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StainTheMind
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_name_among(you(), &nonland()),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::Chosen(ChosenKind::CardName),
                Found::Exile,
            ),
        ]))])
    .card();
