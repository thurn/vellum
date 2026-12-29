// Generated from the card store by `just card header`: notes go below the end marker.
//! Dyfed, the Guiding Hand {3}{U}{U}
//! Legendary Planeswalker — Dyfed, loyalty 4
//!
//! +1: Create two tapped Powerstone tokens. (They're artifacts with "{T}: Add {C}. This mana can't
//! be spent to cast a nonartifact spell.")
//! −X: Untap X target artifacts.
//! −6: Search your library for an artifact card, put it onto the battlefield, then shuffle.
//! Dyfed, the Guiding Hand can be your commander.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::DyfedTheGuidingHand
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tapped_tokens(you(), &POWERSTONE, 2)),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::loyalty(-6)).effect(&search(
            you(),
            Filter::Types(Types::ARTIFACT),
            Found::OntoBattlefield,
        )),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&POWERSTONE]);
