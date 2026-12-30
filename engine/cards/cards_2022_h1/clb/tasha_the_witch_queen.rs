// Generated from the card store by `just card header`: notes go below the end marker.
//! Tasha, the Witch Queen {3}{U}{B}
//! Legendary Planeswalker — Tasha, loyalty 4
//!
//! Whenever you cast a spell you don't own, create a 3/3 black Demon creature token.
//! +1: Draw a card. For each opponent, exile up to one target instant or sorcery card from that
//! player's graveyard and put a page counter on it.
//! −3: You may cast a spell from among cards in exile with page counters on them without paying its
//! mana cost.
//! Tasha, the Witch Queen can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tasha, the Witch Queen
static DEMON: CardDef = Token::DemonToken.card();

/// "Cards in exile with page counters on them", whoever owns them and whatever put them there.
const PAGES: Objects = Objects::All {
    zone: Zone::Exile,
    filter: with_counter(CounterKind::Page),
};

pub static CARD: CardDef = Printed::TashaTheWitchQueen
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Not(&Filter::Owned(&Players::You)),
        ))
        .effect(&create_tokens(you(), &DEMON, 1)),
        Ability::activated(Cost::loyalty(1))
            .target(
                &TargetSpec::up_to_one(TargetKind::GraveyardCard, instant_or_sorcery())
                    .for_each_opponent(),
            )
            .effect(&sequence(&[
                draw(you(), 1),
                exile(target()),
                add_counters(those(), CounterKind::Page, 1),
            ])),
        Ability::activated(Cost::loyalty(-3)).effect(&may_cast_free(you(), PAGES)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&DEMON]);
