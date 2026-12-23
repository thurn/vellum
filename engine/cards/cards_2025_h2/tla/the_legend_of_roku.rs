// Generated from the card store by `just card header`: notes go below the end marker.
//! The Legend of Roku {2}{R}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Exile the top three cards of your library. Until the end of your next turn, you may play
//! those cards.
//! II — Add one mana of any color.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Avatar Roku
//! Legendary Creature — Avatar, 4/4
//!
//! Firebending 4 (Whenever this creature attacks, add {R}{R}{R}{R}. This mana lasts until end of
//! combat.)
//! {8}: Create a 4/4 red Dragon creature token with flying and firebending 4.
// End of the generated card header.

use crate::prelude::*;

static DRAGON: CardDef = Token::DragonToken
    .keywords(Keywords::FLYING)
    .abilities(&[firebending(4)])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::TheLegendOfRoku,
    PrintedShape::TheLegendOfRoku,
    &[
        Printed::TheLegendOfRoku.abilities(&[
            Ability::chapter(1).effect(&sequence(&[
                exile(top_of_library(&Players::You, 3)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
            Ability::chapter(2).effect(&add_mana_of_one_color(you(), Amount::Fixed(1))),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::AvatarRoku.abilities(&[
            firebending(4),
            Ability::activated(Cost::mana(mana("{8}")))
                .effect(&create_tokens(you(), &DRAGON, 1)),
        ]),
    ],
)
.creating(&[&DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
