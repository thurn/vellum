// Generated from the card store by `just card header`: notes go below the end marker.
//! Lukka, Bound to Ruin {2}{R}{R/G/P}{G}
//! Legendary Planeswalker — Lukka, loyalty 5
//!
//! Compleated ({R/G/P} can be paid with {R}, {G}, or 2 life. If life was paid, this planeswalker
//! enters with two fewer loyalty counters.)
//! +1: Add {R}{G}. Spend this mana only to cast creature spells or activate abilities of creatures.
//! −1: Create a 3/3 green Phyrexian Beast creature token with toxic 1.
//! −4: Lukka deals X damage divided as you choose among any number of target creatures and/or
//! planeswalkers, where X is the greatest power among creatures you control as you activate this
//! ability.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

static PHYREXIAN_BEAST: CardDef = Token::PhyrexianBeastToken
    .abilities(&[Ability::toxic(1)])
    .card();

static CREATURES_ONLY: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&creature()),
    rider: None,
};

/// One mana of `kind`, for creatures only.
const fn one_restricted(kind: ManaColor) -> Effect {
    add_restricted_mana_of_kind(you(), kind, Amount::Fixed(1), &CREATURES_ONLY)
}

/// "The greatest power among creatures you control."
const GREATEST_POWER: Amount = Amount::Greatest(
    Stat::Power,
    &permanents(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::LukkaBoundToRuin
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            one_restricted(ManaColor::Red),
            one_restricted(ManaColor::Green),
        ])),
        Ability::activated(Cost::loyalty(-1)).effect(&create_tokens(you(), &PHYREXIAN_BEAST, 1)),
        Ability::activated(Cost::loyalty(-4))
            .target(
                &TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]))
                .range(0, u8::MAX),
            )
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
                amount: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&GREATEST_POWER),
                },
            }),
    ])
    .card()
    .creating(&[&PHYREXIAN_BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
