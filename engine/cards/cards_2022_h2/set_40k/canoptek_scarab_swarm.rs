// Generated from the card store by `just card header`: notes go below the end marker.
//! Canoptek Scarab Swarm {4}
//! Artifact Creature — Insect, 1/1
//!
//! Flying
//! Feeder Mandibles — When this creature enters, exile target player's graveyard. For each artifact
//! or land card exiled this way, create a 1/1 colorless Insect artifact creature token with flying.
// End of the generated card header.
// Provisional (unread 387dcc635f00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Canoptek Scarab Swarm
static INSECT: CardDef = Token::InsectTokenC.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::CanoptekScarabSwarm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(graveyard_of(&target_player())),
            create_tokens_arriving(
                you(),
                &INSECT,
                Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::AnyOf(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]),
                )),
                Arrival::NONE,
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Feeder Mandibles")])
    .card()
    .creating(&[&INSECT]);
