// Generated from the card store by `just card header`: notes go below the end marker.
//! Infinite Diversity {7}{R}{R}
//! Sorcery
//!
//! Federation — Exile target instant or sorcery card from your graveyard. Copy that card X times,
//! where X is the number of creature types among non-Borg creatures you control. You may cast the
//! copies without paying their mana costs. Exile Infinite Diversity.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEDERATION: Amount = Amount::Distinct(
    Quality::CreatureType,
    &permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Subtype(Subtype::Borg)),
    ])),
);

pub static CARD: CardDef = Printed::InfiniteDiversity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            exile_linked(target()),
            do_times(&FEDERATION, &may_cast_copy_free(you(), exiled_with_this())),
            exile(this()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Federation")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::InfiniteDiversity;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("two creature types copy the card twice")
        .hand(P0, &[SELF])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Prop::FlashCreature,
            ],
        )
        .graveyard(P0, &[Prop::Sorcery])
        .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
        .actions(&[
            ME.casts(SELF),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
            ME.targets(Prop::Vanilla),
            ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
            ME.targets(Prop::Flier),
            Resolve,
            Resolve,
            THEM.life(26),
            ME.has(Zone::Exile, Prop::Sorcery, 1),
            ME.has(Zone::Exile, SELF, 1),
        ])];
}
