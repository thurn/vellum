// Generated from the card store by `just card header`: notes go below the end marker.
//! Cauldron Dance {4}{B}{R}
//! Instant
//!
//! Cast this spell only during combat.
//! Return target creature card from your graveyard to the battlefield. That creature gains haste.
//! Return it to your hand at the beginning of the next end step.
//! You may put a creature card from your hand onto the battlefield. That creature gains haste. Its
//! controller sacrifices it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CauldronDance
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
                sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Both creatures gain haste, one returns to hand and the other is sacrificed")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::CauldronDance, Prop::GreenCreature])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(Card::CauldronDance),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::GreenCreature, 1),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.chooses(DecisionKind::TriggerOrder, Card::CauldronDance),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        Scenario::new(
            "Declining the creature from hand keeps it, and the returned one still goes back",
        )
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::CauldronDance, Prop::GreenCreature])
        .graveyard(P0, &[Prop::Vanilla])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.casts(Card::CauldronDance),
            Resolve,
            ME.done_picking(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            ME.has(Zone::Hand, Prop::GreenCreature, 1),
        ]),
        Scenario::new("An opponent who takes the creature from hand is the one who sacrifices it")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::CauldronDance, Prop::GreenCreature])
            .hand(P1, &[Card::RayOfCommand])
            .graveyard(P0, &[Prop::Vanilla])
            .interaction(&[Card::RayOfCommand])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(Card::CauldronDance),
                Resolve,
                ME.picks_up_to(Prop::GreenCreature),
                THEM.casts(Card::RayOfCommand),
                THEM.targets(Prop::GreenCreature),
                THEM.controls(Prop::GreenCreature, 1),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.passes(),
                ME.chooses(DecisionKind::TriggerOrder, Card::CauldronDance),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenCreature, 0),
            ]),
        Scenario::new("With no creature card in hand, only the returned one comes back")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::CauldronDance])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.casts(Card::CauldronDance),
                Resolve,
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
    ];
}
