// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurl Through Hell {2}{B}{R}
//! Instant
//!
//! Exile target creature. Until the end of your next turn, you may cast that card and you may spend
//! mana as though it were mana of any color to cast that spell.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurlThroughHell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.any_color(),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HURL: &str = Card::HurlThroughHell;
    const BEARS: &str = Prop::GreenCreature;
    const LANDS: [&str; 10] = [
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A creature exiled by Hurl Through Hell is cast with any color of mana")
            .battlefield(P0, &LANDS)
            .hand(P0, &[HURL])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(HURL),
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Exile, BEARS, 1),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("A second Hurl Through Hell finds its target gone")
            .battlefield(P0, &LANDS)
            .hand(P0, &[HURL, HURL])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(HURL),
                ME.targets(BEARS),
                ME.casts(HURL),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, HURL, 2),
                THEM.has(Zone::Exile, BEARS, 1),
            ]),
    ];
}
