// Generated from the card store by `just card header`: notes go below the end marker.
//! Hama, the Bloodbender {2}{U/B}{U/B}{U/B}
//! Legendary Creature — Human Warlock, 3/3
//!
//! When Hama enters, target opponent mills three cards. Exile up to one noncreature, nonland card
//! from that player's graveyard. For as long as you control Hama, you may cast the exiled card
//! during your turn by waterbending {X} rather than paying its mana cost, where X is its mana
//! value. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each
//! one pays for {1}.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A noncreature, nonland card from that player's graveyard".
const MILLED_OR_THERE: Objects = Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &target_player(),
    filter: Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
};

pub static CARD: CardDef = Printed::HamaTheBloodbender
    .abilities(&[when_enters(&sequence(&[
        mill(target_player(), 3),
        may_choose(you(), MILLED_OR_THERE, Prompt::new(Purpose::Choose).most(1)),
        exile(those()),
        permit_cast(
            you(),
            those(),
            Duration::WhileSource(SourceBound::YOU_CONTROL),
            CastTerms::PLAIN
                .during_your_turn()
                .waterbending_mana_value(),
        ),
    ]))
    .target(&TargetSpec::opponent())])
    .card();
