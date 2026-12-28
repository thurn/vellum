// Generated from the card store by `just card header`: notes go below the end marker.
//! Bound {3}{B}{G}
//! Instant
//!
//! Sacrifice a creature. Return up to X cards from your graveyard to your hand, where X is the
//! number of colors that creature was. Exile this card.
//!
//! Determined {G}{U}
//! Instant
//!
//! Other spells you control can't be countered this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BoundDetermined,
    PrintedShape::Bound,
    &[
        Printed::Bound.abilities(&[Ability::spell().effect(&sequence(&[
            sacrifice_chosen(you(), creature(), 1),
            Effect::ChooseCards {
                player: you(),
                among: graveyard_of(&Players::You),
                count: Amount::ColorsOf(sacrificed()),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
            exile(this()),
        ]))]),
        Printed::Determined.abilities(&[Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: you(),
                    what: Governed::Counter(Objects::All {
                        zone: Zone::Stack,
                        filter: Filter::Any,
                    }),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
