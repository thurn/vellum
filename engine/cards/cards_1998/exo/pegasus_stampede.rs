// Generated from the card store by `just card header`: notes go below the end marker.
//! Pegasus Stampede {1}{W}
//! Sorcery
//!
//! Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast
//! this spell. If you do, put this card into your hand as it resolves.)
//! Create a 1/1 white Pegasus creature token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PEGASUS: CardDef = Token::PegasusToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PegasusStampede
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &PEGASUS, 1))])
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    }])
    .card()
    .creating(&[&PEGASUS]);
