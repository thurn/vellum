// Generated from the card store by `just card header`: notes go below the end marker.
//! S.S. Botany Bay {3}
//! Legendary Artifact — Spacecraft, 3/5
//!
//! {T}: Each opponent exiles a card from their graveyard. You may exile a card from your graveyard.
//! Station
//! 8+ | Flying
//! Whenever S.S. Botany Bay deals combat damage to a player, return each creature card you own
//! exiled with it to the battlefield.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_THEIRS: Effect = sequence(&[
    choose(
        that_player(),
        cards_in(Zone::Graveyard, &that_player(), Filter::Any),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile_linked(those()),
]);

pub static CARD: CardDef = Printed::SSBotanyBay
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            for_each_player(Players::EachOpponent, &EXILE_THEIRS),
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &return_to_battlefield(matching(
                &exiled_with_this(),
                Filter::All(&[creature(), Filter::Owned(&Players::You)]),
            )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAY: &str = Card::SSBotanyBay;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Both graveyards lose a card and combat damage returns only yours")
                .permanents(P0, &[Permanent::new(BAY).counters(CounterKind::Charge, 8)])
                .graveyard(P0, &[Prop::Vanilla])
                .graveyard(P1, &[Prop::GreenCreature])
                .library(P0, &[Card::Island, Card::Island])
                .library(P1, &[Card::Island, Card::Island])
                .actions(&[
                    ME.activates(BAY, 0),
                    Resolve,
                    ME.yes(),
                    THEM.has(Zone::Exile, Prop::GreenCreature, 1),
                    ME.has(Zone::Exile, Prop::Vanilla, 1),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BAY),
                    advance_to(3, TurnStep::PostcombatMain),
                    THEM.life(17),
                    ME.controls(Prop::Vanilla, 1),
                    THEM.has(Zone::Exile, Prop::GreenCreature, 1),
                ]),
        ];
}
