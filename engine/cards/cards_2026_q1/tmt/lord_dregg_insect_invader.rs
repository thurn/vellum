// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Dregg, Insect Invader {3}{B}
//! Legendary Creature — Insect Warrior, 3/2
//!
//! Flying
//! Disappear — At the beginning of your end step, if a permanent left the battlefield under your
//! control this turn, create a 1/1 black Insect Warrior creature token with flying.
//! {3}{G}, Sacrifice a token: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lord Dregg, Insect Invader
static INSECT_WARRIOR: CardDef = Token::InsectWarriorToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LordDreggInsectInvader
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &INSECT_WARRIOR, 1)),
        Ability::activated(Cost::of(
            mana("{3}{G}"),
            &[CostPart::sacrifice(Filter::Token)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Disappear")])
    .card()
    .creating(&[&INSECT_WARRIOR]);
