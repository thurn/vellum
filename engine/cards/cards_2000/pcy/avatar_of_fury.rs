// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Fury {6}{R}{R}
//! Creature — Avatar, 6/6
//!
//! If an opponent controls seven or more lands, this spell costs {6} less to cast.
//! Flying
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The lands a player controls, asked of each opponent in turn.
static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::AvatarOfFury
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(6),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Most(Players::EachOpponent, &LANDS),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SIX: &[&str] = &[
        "Forest", "Forest", "Forest", "Forest", "Forest", "Forest",
    ];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Avatar of Fury does not add up three opponents' lands")
                .seats(4)
                .battlefield(
                    P0,
                    &[
                        "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
                        "Mountain", "Mountain",
                    ],
                )
                .battlefield(P1, SIX)
                .battlefield(P2, SIX)
                .battlefield(P3, SIX)
                .hand(P0, &[Card::AvatarOfFury])
                .actions(&[
                    ME.casts(Card::AvatarOfFury),
                    Resolve,
                    ME.tapped("Mountain", 8),
                ]),
        ];
}
