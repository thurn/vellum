// Generated from the card store by `just card header`: notes go below the end marker.
//! Breeches, Brazen Plunderer {3}{R}
//! Legendary Creature — Goblin Pirate, 3/3
//!
//! Menace
//! Whenever one or more Pirates you control deal damage to your opponents, exile the top card of
//! each of those opponents' libraries. You may play those cards this turn, and you may spend mana
//! as though it were mana of any color to cast those spells.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;

pub static CARD: CardDef = Printed::BreechesBrazenPlunderer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::sources_damage_players(
            Filter::All(&[
                Filter::Subtype(Subtype::Pirate),
                Filter::Whose(&Players::You),
            ]),
            Players::EachOpponent,
            Dealing::Any,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&Players::DamagedOpponents, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().any_color().worded_this_turn(),
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
