// Generated from the card store by `just card header`: notes go below the end marker.
//! Madame Hydra, Reanimated {3}{B}
//! Legendary Creature — Human Horror Villain, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Madame Hydra gets +1/+1 for each creature card in your graveyard.
//! Whenever Madame Hydra enters or attacks, mill two cards. (Put the top two cards of your library
//! into your graveyard.)
// End of the generated card header.
// Phase draft f42283dcc019: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = mill(you(), 2);

pub static CARD: CardDef = Printed::MadameHydraReanimated
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                PtSigns::Plus,
            )],
        }),
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
