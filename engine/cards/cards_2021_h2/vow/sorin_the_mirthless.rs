// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin the Mirthless {2}{B}{B}
//! Legendary Planeswalker — Sorin, loyalty 4
//!
//! +1: Look at the top card of your library. You may reveal that card and put it into your hand. If
//! you do, you lose life equal to its mana value.
//! −2: Create a 2/3 black Vampire creature token with flying and lifelink.
//! −7: Sorin deals 13 damage to any target. You gain 13 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Sorin the Mirthless
static VAMPIRE: CardDef = Token::VampireTokenB
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .card();

pub static CARD: CardDef = Printed::SorinTheMirthless
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 1)),
            may(
                you(),
                &sequence(&[
                    reveal(those()),
                    return_to_hand(those()),
                    Effect::LoseLife {
                        player: you(),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &VAMPIRE, 1)),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(13),
                gain_life(you(), 13),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Stop])])
    .card()
    .creating(&[&VAMPIRE]);
