// Generated from the card store by `just card header`: notes go below the end marker.
//! Toby, Beastie Befriender {2}{W}
//! Legendary Creature — Human Wizard, 1/1
//!
//! When Toby enters, create a 4/4 white Beast creature token with "This token can't attack or block
//! alone."
//! As long as you control four or more creature tokens, creature tokens you control have flying.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Alone {
            attack: true,
            block: true,
            creatures: Objects::This,
        },
        when: When::AsUsual,
    })])
    .card();

const YOUR_CREATURE_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Token,
]));

pub static CARD: CardDef = Printed::TobyBeastieBefriender
    .abilities(&[
        when_enters(&create_tokens(you(), &BEAST, 1)),
        Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURE_TOKENS,
            condition: Some(Condition::Compare(
                Amount::Count(&YOUR_CREATURE_TOKENS),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOBY: &str = Card::TobyBeastieBefriender;

    pub const SCENARIOS: &[Scenario] = &[
        // One Beast is short of the four creature tokens that give them flying.
        Scenario::new("Toby enters with a single 4/4 Beast token")
            .hand(P0, &[TOBY])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(TOBY),
                Resolve,
                Resolve,
                ME.controls("Beast Token", 1),
                ME.pt("Beast Token", 4, 4),
            ]),
    ];
}
