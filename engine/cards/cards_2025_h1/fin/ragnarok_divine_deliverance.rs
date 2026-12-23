// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragnarok, Divine Deliverance
//! Legendary Creature — Beast Avatar, 7/6
//!
//! Reach, vigilance, menace, trample, haste
//! When Ragnarok dies, destroy target permanent and return target nonlegendary permanent card from
//! your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLEGENDARY_PERMANENT_CARD: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = card_with_shape(
    Card::RagnarokDivineDeliverance,
    PrintedShape::RagnarokDivineDeliverance,
    &[Printed::RagnarokDivineDeliverance
        .keywords(
            Keywords::REACH
                .union(Keywords::VIGILANCE)
                .union(Keywords::MENACE)
                .union(Keywords::TRAMPLE)
                .union(Keywords::HASTE),
        )
        .abilities(&[Ability::triggered(&Trigger::DIES)
            .targeting(&[
                TargetSpec::permanent(Filter::Any),
                TargetSpec::graveyard_card(NONLEGENDARY_PERMANENT_CARD),
            ])
            .effect(&sequence(&[
                destroy(target()),
                return_to_battlefield(nth_target(1)),
            ]))])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VANILLE: &str = Card::VanilleCheerfulLcie;
    const FANG: &str = Card::FangFearlessLcie;
    const RAGNAROK: &str = Card::RagnarokDivineDeliverance;

    pub const SCENARIOS: &[Scenario] = &[
        // Vanille and Fang meld at your first main phase. Destroyed, Ragnarok destroys a
        // permanent and returns a nonlegendary permanent card.
        Scenario::new("Ragnarok melds, dies, destroys and returns")
            .interaction(&[VANILLE, FANG, Card::GetLost])
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    VANILLE,
                    FANG,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::GetLost])
            .graveyard(P0, &[Prop::FlashCreature])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.controls(RAGNAROK, 1),
                ME.casts(Card::GetLost),
                ME.targets(RAGNAROK),
                Resolve,
                // Its owner orders the two cards of the melded permanent in the graveyard.
                ME.picks(FANG),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(Prop::FlashCreature, 1),
                ME.has(Zone::Graveyard, VANILLE, 1),
                ME.has(Zone::Graveyard, FANG, 1),
            ]),
    ];
}
