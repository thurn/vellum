// Generated from the card store by `just card header`: notes go below the end marker.
//! To the Slaughter {2}{B}
//! Instant
//!
//! Target player sacrifices a creature or planeswalker of their choice.
//! Delirium — If there are four or more card types among cards in your graveyard, instead that
//! player sacrifices a creature and a planeswalker of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToTheSlaughter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &sacrifice_by_filters(
                target_player(),
                &[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ],
            ),
            &sacrifice_chosen(
                target_player(),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                1,
            ),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLAUGHTER: &str = Card::ToTheSlaughter;
    // On its controller's turn, a Human Soldier creature that is still a planeswalker.
    const GIDEON: &str = Card::GideonBlackblade;

    // P0's graveyard holds a land, an artifact, a creature and an instant.
    const DELIRIUM: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Swamp; 3])
        .hand(P0, &[SLAUGHTER])
        .graveyard(P0, &[Card::Swamp, Prop::ColorlessCreature, SLAUGHTER]);

    // The same, in P1's main phase. P1 can respond, so the spell waits on the stack.
    const THEIR_TURN: Scenario = DELIRIUM
        .interaction(&[GIDEON])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P1, &[SLAUGHTER]);

    pub const SCENARIOS: &[Scenario] = &[
        // The spell itself, still on the stack, is not one of the card types.
        Scenario::new("With three card types the player chooses one of the two")
            .battlefield(P0, &[Card::Swamp; 3])
            .hand(P0, &[SLAUGHTER])
            .graveyard(P0, &[Card::Swamp, Prop::ColorlessCreature])
            .battlefield(P1, &[Prop::Flier, Prop::Planeswalker])
            .actions(&[
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(Prop::Planeswalker),
                THEM.controls(Prop::Planeswalker, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        DELIRIUM
            .titled("With delirium the player sacrifices a creature and a planeswalker")
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature, Prop::Planeswalker])
            .actions(&[
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(Prop::GreenCreature),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Planeswalker, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        DELIRIUM
            .titled("With delirium a player with no planeswalker sacrifices only a creature")
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.controls(Prop::Flier, 0),
            ]),
        THEIR_TURN
            .titled("A planeswalker that is a creature does not save the other creature")
            .battlefield(
                P1,
                &[GIDEON, Prop::Flier, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .actions(&[
                THEM.passes(),
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.controls(GIDEON, 0),
                THEM.controls(Prop::Flier, 0),
            ]),
        THEIR_TURN
            .titled("A planeswalker that is a creature can be the creature")
            .battlefield(
                P1,
                &[
                    GIDEON,
                    Prop::Flier,
                    Prop::Planeswalker,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                THEM.passes(),
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(GIDEON),
                THEM.controls(GIDEON, 0),
                THEM.controls(Prop::Planeswalker, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        THEIR_TURN
            .titled("A planeswalker that is a creature can be the planeswalker")
            .battlefield(
                P1,
                &[
                    GIDEON,
                    Prop::Flier,
                    Prop::Planeswalker,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                THEM.passes(),
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.picks(Prop::Flier),
                THEM.picks(GIDEON),
                THEM.controls(GIDEON, 0),
                THEM.controls(Prop::Flier, 0),
                THEM.controls(Prop::Planeswalker, 1),
            ]),
        THEIR_TURN
            .titled("One permanent of both types is sacrificed alone")
            .battlefield(P1, &[GIDEON, Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                THEM.passes(),
                ME.casts(SLAUGHTER),
                ME.targets_player(THEM),
                Resolve,
                THEM.controls(GIDEON, 0),
            ]),
    ];
}
