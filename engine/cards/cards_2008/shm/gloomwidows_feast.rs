// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomwidow's Feast {3}{G}
//! Instant
//!
//! Destroy target creature with flying. If that creature was blue or black, create a 1/2 green
//! Spider creature token with reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::GloomwidowsFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Keywords(Keywords::FLYING),
        ])))
        .effect(&if_else(
            Condition::Is(target(), Filter::Colors(Colors::BLUE.union(Colors::BLACK))),
            &sequence(&[destroy(target()), create_tokens(you(), &SPIDER, 1)]),
            &destroy(target()),
        ))])
    .card()
    .creating(&[&SPIDER]);
