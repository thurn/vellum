// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiders-Man, Heroic Horde {1}{G}
//! Legendary Creature — Spider Hero, 2/3
//!
//! Web-slinging {4}{G}{G} (You may cast this spell for {4}{G}{G} if you also return a tapped
//! creature you control to its owner's hand.)
//! When Spiders-Man enters, if they were cast using web-slinging, you gain 3 life and create two
//! 2/1 green Spider creature tokens with reach.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::SpidersManHeroicHorde
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 3),
        create_tokens(you(), &SPIDER, 2),
    ]))
    .only_if(&Condition::Paid(CastingKind::WebSlinging))])
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{4}{G}{G}"),
    )])
    .card()
    .creating(&[&SPIDER]);
