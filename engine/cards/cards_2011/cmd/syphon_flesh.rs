// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Flesh {4}{B}
//! Sorcery
//!
//! Each other player sacrifices a creature of their choice. You create a 2/2 black Zombie creature
//! token for each creature sacrificed this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::SyphonFlesh
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(Players::EachOther(&Players::You), creature(), 1),
        create_tokens_arriving(
            you(),
            &ZOMBIE,
            Amount::Count(&Objects::Sacrificed),
            Arrival::NONE,
        ),
    ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&ZOMBIE]);
