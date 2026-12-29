// Generated from the card store by `just card header`: notes go below the end marker.
//! Champions from Beyond {X}{W}{W}
//! Enchantment
//!
//! When this enchantment enters, create X 1/1 colorless Hero creature tokens.
//! Light Party — Whenever you attack with four or more creatures, scry 2, then draw a card.
//! Full Party — Whenever you attack with eight or more creatures, those creatures get +4/+4 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Champions from Beyond
static HERO: CardDef = Token::HeroToken.card();

pub static CARD: CardDef = Printed::ChampionsFromBeyond
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &HERO,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(4),
        ))
        .effect(&sequence(&[scry(you(), 2), draw(you(), 1)])),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(8),
        ))
        .effect(&modify(
            Objects::Carried,
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .flavor_words(&[
        FlavorWord::new(1, "Light Party"),
        FlavorWord::new(2, "Full Party"),
    ])
    .card()
    .creating(&[&HERO]);

