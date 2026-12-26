// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromentia {1}{B}{B}
//! Sorcery
//!
//! Choose a card name other than a basic land card name. Search target opponent's graveyard, hand,
//! and library for any number of cards with that name and exile them. That player shuffles, then
//! creates a 2/2 black Zombie creature token for each card exiled from their hand this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Necromentia
static ZOMBIE: CardDef = Token::ZombieToken.card();

const NOT_BASIC_LAND: Filter = Filter::Not(&Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
]));

pub static CARD: CardDef = Printed::Necromentia
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_name_among(you(), &NOT_BASIC_LAND),
            search_zones(
                you(),
                &target_player(),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::Chosen(ChosenKind::CardName),
                Found::ExileCounting { from: Zone::Hand },
            ),
            create_tokens_arriving(target_player(), &ZOMBIE, Amount::ThatMany, Arrival::NONE),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);
