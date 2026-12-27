// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Hellkite {4}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Landfall — Whenever a land you control enters, this creature deals 1 damage to any target. If
//! that land is a Mountain, this creature deals 2 damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AkoumHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Is(that_card(), Filter::Subtype(Subtype::Mountain)),
            &deal_damage_to_any_target(2),
            &deal_damage_to_any_target(1),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HELLKITE: &str = Card::AkoumHellkite;
    const BASE: Scenario = Scenario::setup().battlefield(P0, &[HELLKITE]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Akoum Hellkite: a land with two basic types is a Mountain")
            .interaction(&[Card::Taiga])
            .hand(P0, &[Card::Taiga])
            .actions(&[
                ME.plays(Card::Taiga),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
        BASE.titled("Akoum Hellkite: a land that is no Mountain deals 1 damage")
            .hand(P0, &[Card::Island])
            .actions(&[
                ME.plays(Card::Island),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
        BASE.titled("Akoum Hellkite: a Mountain destroyed in response still counts")
            .interaction(&[Card::Taiga, Card::StripMine])
            .hand(P0, &[Card::Taiga])
            .battlefield(P1, &[Card::StripMine])
            .actions(&[
                ME.plays(Card::Taiga),
                ME.targets_player(THEM),
                THEM.activates(Card::StripMine, 1),
                THEM.targets(Card::Taiga),
                Resolve,
                ME.has(Zone::Graveyard, Card::Taiga, 1),
                THEM.life(18),
            ]),
        BASE.titled("Akoum Hellkite: a land that enters as a Mountain under Blood Moon")
            .interaction(&[Card::BloodMoon])
            .hand(P0, &[Prop::NonbasicLand])
            .battlefield(P1, &[Card::BloodMoon])
            .actions(&[
                ME.plays(Prop::NonbasicLand),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
    ];
}
