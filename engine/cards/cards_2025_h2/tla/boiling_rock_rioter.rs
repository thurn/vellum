// Generated from the card store by `just card header`: notes go below the end marker.
//! Boiling Rock Rioter {2}{B}
//! Creature — Human Rogue Ally, 3/3
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! Tap an untapped Ally you control: Exile target card from a graveyard.
//! Whenever this creature attacks, you may cast an Ally spell from among cards you own exiled with
//! this creature.
// End of the generated card header.
// Provisional (no-oracle, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilingRockRioter
    .abilities(&[
        firebending(1),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Subtype(Subtype::Ally),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::graveyard_card(Filter::Any))
        .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::MayCast {
            player: you(),
            card: matching(&Objects::ExiledWithThis, Filter::Owned(&Players::You)),
            terms: &CastTerms::PLAIN.spells(&Filter::Subtype(Subtype::Ally)),
            free_below: None,
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RIOTER: &str = Card::BoilingRockRioter;
    const KATARA: &str = Card::KataraBendingProdigy;
    const YUE: &str = Card::YueTheMoonSpirit;

    /// Each player's own Rioter is exiled from their graveyard by tapping an Ally that is not the
    /// attacker. The attack offers only the card its controller owns, and it costs mana: the {R}
    /// that firebending added and two Swamps.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "firebending pays for the Ally you own, and the opponent's exiled Ally is not offered",
        )
        .interaction(&[KATARA, YUE])
        .battlefield(P0, &[RIOTER, KATARA, YUE, Card::Swamp, Card::Swamp])
        .graveyard(P0, &[RIOTER])
        .graveyard(P1, &[KATARA])
        .actions(&[
            ME.activates(RIOTER, 1),
            ME.targets(RIOTER),
            ME.picks(YUE),
            Resolve,
            ME.has(Zone::Exile, RIOTER, 1),
            ME.activates(RIOTER, 1),
            ME.picks(KATARA),
            Resolve,
            THEM.has(Zone::Exile, KATARA, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RIOTER),
            // The cast goes on the stack first, so that firebending resolves before it.
            ME.answers(
                DecisionKind::TriggerOrder,
                Pick::Trigger {
                    card: RIOTER,
                    ability: 2,
                },
            ),
            Resolve,
            ME.mana(ManaColor::Red, 1),
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, RIOTER),
            Resolve,
            ME.controls(RIOTER, 2),
            ME.has_cards(Zone::Exile, 0),
            THEM.has(Zone::Exile, KATARA, 1),
        ]),
        Scenario::new("does not offer a non-Ally spell you own exiled with this creature")
            .battlefield(P0, &[RIOTER, Card::Island, Card::Island])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                ME.activates(RIOTER, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RIOTER),
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: RIOTER,
                        ability: 2,
                    },
                ),
                Resolve,
                ME.mana(ManaColor::Red, 1),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
