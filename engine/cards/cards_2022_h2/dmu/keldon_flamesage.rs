// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Flamesage {2}{R}
//! Creature — Human Shaman, 2/3
//!
//! Enlist
//! Whenever this creature attacks, look at the top X cards of your library, where X is this
//! creature's power. You may exile an instant or sorcery card with mana value X or less from among
//! them. Put the rest on the bottom of your library in a random order. You may cast the exiled card
//! without paying its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_A_SPELL: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::All(&[
        instant_or_sorcery(),
        Filter::stat(
            Stat::ManaValue,
            Comparison::AtMost,
            StatValue::Amount(&Amount::Power(Objects::This)),
        ),
    ]),
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::KeldonFlamesage
    .abilities(&[
        Ability::enlist(),
        whenever_attacks(&sequence(&[
            dig_looking(
                you(),
                Amount::Power(this()),
                Taken::Choose(&EXILE_A_SPELL),
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
            may_cast_free(you(), those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGE: &str = Card::KeldonFlamesage;
    const SPELL: &str = Prop::Sorcery;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("attacking exiles a cheap instant from the top cards and casts it free")
                .battlefield(P0, &[SAGE])
                .battlefield(P1, &[Prop::Vanilla])
                .library(P0, &[SPELL, Card::Island])
                .actions(&[
                    ME.attacks_with(SAGE),
                    Resolve,
                    ME.yes(),
                    ME.chooses(DecisionKind::CastOffer, SPELL),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    THEM.life(23),
                ]),
        ];
}
