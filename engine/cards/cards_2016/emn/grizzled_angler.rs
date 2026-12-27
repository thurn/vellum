// Generated from the card store by `just card header`: notes go below the end marker.
//! Grizzled Angler {2}{U}
//! Creature — Human, 2/3
//!
//! {T}: Mill two cards. Then if there is a colorless creature card in your graveyard, transform
//! this creature. (To mill two cards, put the top two cards of your library into your graveyard.)
//!
//! Grisly Anglerfish
//! Creature — Eldrazi Fish, 4/5
//!
//! {6}: Creatures your opponents control attack this turn if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COLORLESS_CREATURE_IN_GY: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::All(&[Filter::Colorless, Filter::Types(Types::CREATURE)]),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::GrizzledAngler,
    PrintedShape::GrizzledAngler,
    &[
        Printed::GrizzledAngler.abilities(&[Ability::activated(Cost::TAP).effect(&sequence(
            &[
                mill(you(), 2),
                if_then(COLORLESS_CREATURE_IN_GY, &transform(this())),
            ],
        ))]),
        Printed::GrislyAnglerfish.abilities(&[Ability::activated(Cost::mana(mana("{6}"))).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]))),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
