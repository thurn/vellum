// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodi Squire {4}{W}
//! Creature — Spirit Cleric, 3/3
//!
//! Flying
//! Will of the council — When this creature enters, starting with you, each player votes for an
//! artifact, creature, or enchantment card in your graveyard. Return each card with the most votes
//! or tied for most votes to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_CREATURE_OR_ENCHANTMENT: Filter = Filter::Types(
    Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::ENCHANTMENT),
);

pub static CARD: CardDef = Printed::CustodiSquire
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::vote_for_cards(
        ARTIFACT_CREATURE_OR_ENCHANTMENT,
        &return_to_hand(Objects::VoteLeaders),
    ))])
    .card();
