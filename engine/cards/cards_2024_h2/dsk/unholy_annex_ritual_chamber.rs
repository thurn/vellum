// Generated from the card store by `just card header`: notes go below the end marker.
//! Unholy Annex {2}{B}
//! Enchantment — Room
//!
//! At the beginning of your end step, draw a card. If you control a Demon, each opponent loses 2
//! life and you gain 2 life. Otherwise, you lose 2 life.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Ritual Chamber {3}{B}{B}
//! Enchantment — Room
//!
//! When you unlock this door, create a 6/6 black Demon creature token with flying.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEMON: CardDef = Token::DemonToken.keywords(Keywords::FLYING).card();

static DRAIN: Effect = sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]);

static LOSE: Effect = lose_life(you(), 2);

pub static CARD: CardDef = room(&doors(
    Card::UnholyAnnexRitualChamber,
    &halves(
        Printed::UnholyAnnex.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            if_else(
                exists(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Demon),
                    yours(),
                ]))),
                &DRAIN,
                &LOSE,
            ),
        ]))]),
        Printed::RitualChamber.abilities(&[when_unlocked(&create_tokens(you(), &DEMON, 1))]),
    ),
))
.creating(&[&DEMON]);
