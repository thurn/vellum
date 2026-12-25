// Generated from the card store by `just card header`: notes go below the end marker.
//! Greed's Gambit {3}{B}
//! Enchantment
//!
//! When this enchantment enters, you draw three cards, gain 6 life, and create three 2/1 black Bat
//! creature tokens with flying.
//! At the beginning of your end step, you discard a card, lose 2 life, and sacrifice a creature.
//! When this enchantment leaves the battlefield, you discard three cards, lose 6 life, and
//! sacrifice three creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Greed's Gambit
static BAT: CardDef = Token::BatTokenB21.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GreedsGambit
    .abilities(&[
        when_enters(&sequence(&[
            draw(you(), 3),
            gain_life(you(), 6),
            create_tokens(you(), &BAT, 3),
        ]))
        .joined(&[vellum_card::Join::And, vellum_card::Join::And]),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .joined(&[vellum_card::Join::And, vellum_card::Join::And])
            .effect(&sequence(&[
                discard(you(), 1),
                lose_life(you(), 2),
                sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ])),
        Ability::triggered(&Trigger::LEAVES)
            .joined(&[vellum_card::Join::And, vellum_card::Join::And])
            .effect(&sequence(&[
                discard(you(), 3),
                lose_life(you(), 6),
                sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 3),
            ])),
    ])
    .card()
    .creating(&[&BAT]);
