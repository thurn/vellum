// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo, Collector of Tales {2}{G}{U}
//! Legendary Planeswalker — Tamiyo, loyalty 5
//!
//! Spells and abilities your opponents control can't cause you to discard cards or sacrifice
//! permanents.
//! +1: Choose a nonland card name, then reveal the top four cards of your library. Put all cards
//! with the chosen name from among them into your hand and the rest into your graveyard.
//! −3: Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&Players::You);
const NAMED: Filter = Filter::Chosen(ChosenKind::CardName);
const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::TamiyoCollectorOfTales
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantCauseDiscardOrSacrifice,
            when: When::Never,
        }),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            choose_name_among(you(), &NONLAND),
            reveal(top_of_library(&Players::You, 4)),
            return_to_hand(matching(&REVEALED, NAMED)),
            put_into_graveyard(matching(&REVEALED, Filter::Not(&NAMED))),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
