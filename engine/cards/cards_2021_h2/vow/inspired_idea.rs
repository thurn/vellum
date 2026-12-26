// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspired Idea {2}{U}
//! Sorcery
//!
//! Cleave {3}{U}{U} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Draw three cards. [Your maximum hand size is reduced by three for the rest of the game.]
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALLER_HAND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MaximumHandSize(HandSize::Plus(-3)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::InspiredIdea
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 3),
            Effect::ChangeRule {
                rule: &SMALLER_HAND,
                duration: Duration::Indefinite,
            },
        ])),
        Ability::spell().effect(&draw(you(), 3)),
    ])
    .casting(&[CastingOption::cleave(mana("{3}{U}{U}"), 1)])
    .card();
