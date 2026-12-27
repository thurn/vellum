// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Ritual {X}{2}{B}
//! Sorcery
//!
//! Exile X target creature cards from your graveyard. For each creature card exiled this way,
//! create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread afacc4a6d283, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Midnight Ritual
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::MidnightRitual
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens_arriving(
                you(),
                &ZOMBIE,
                Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::Types(Types::CREATURE),
                )),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&ZOMBIE]);
