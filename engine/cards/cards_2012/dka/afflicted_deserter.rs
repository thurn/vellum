// Generated from the card store by `just card header`: notes go below the end marker.
//! Afflicted Deserter {3}{R}
//! Creature — Human Werewolf, 3/2
//!
//! At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
//!
//! Werewolf Ransacker
//! Creature — Werewolf, 5/4
//!
//! Whenever this creature transforms into Werewolf Ransacker, you may destroy target artifact. If
//! that artifact is put into a graveyard this way, this creature deals 3 damage to that artifact's
//! controller.
//! At the beginning of each upkeep, if a player cast two or more spells last turn, transform this
//! creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AfflictedDeserter,
    PrintedShape::AfflictedDeserter,
    &[
        Printed::AfflictedDeserter.abilities(&[werewolf_front()]),
        Printed::WerewolfRansacker.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
            .effect(&sequence(&[
                may(you(), &destroy(target())),
                if_then(
                    Condition::Is(those(), Filter::InZone(Zone::Graveyard)),
                    &deal_damage_to(its_controller(), 3),
                ),
            ])),
            werewolf_back(),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use crate::tokens::TREASURE_TOKEN;

    const DESERTER: &str = Card::AfflictedDeserter;
    const RANSACKER: &str = "Werewolf Ransacker";
    const BAUBLE: &str = Card::MishrasBauble;
    const CITADEL: &str = Card::DarksteelCitadel;
    const REST: &str = Card::RestInPeace;
    const RAGAVAN: &str = Card::RagavanNimblePilferer;

    const fn before_transform(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[DESERTER])
    }

    pub const SCENARIOS: &[Scenario] = &[
        before_transform("A spell-free turn transforms the Deserter and destroys a Bauble")
            .interaction(&[BAUBLE])
            .battlefield(P1, &[BAUBLE, Prop::ColorlessCreature])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.controls(RANSACKER, 1),
                ME.targets(BAUBLE),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Graveyard, BAUBLE, 1),
                THEM.life(17),
            ]),
        before_transform("Declining to destroy the chosen artifact deals no damage")
            .interaction(&[BAUBLE])
            .battlefield(P1, &[BAUBLE, Prop::ColorlessCreature])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.targets(BAUBLE),
                Resolve,
                ME.no(),
                THEM.controls(BAUBLE, 1),
                THEM.life(20),
            ]),
        before_transform("An indestructible artifact stays and its controller takes no damage")
            .interaction(&[CITADEL])
            .battlefield(P1, &[CITADEL])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(RANSACKER, 1),
                THEM.controls(CITADEL, 1),
                THEM.life(20),
            ]),
        before_transform("Rest in Peace exiles the destroyed artifact and prevents the damage")
            .interaction(&[BAUBLE, REST])
            .battlefield(P1, &[BAUBLE, REST])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, BAUBLE, 1),
                THEM.life(20),
            ]),
        before_transform("A regeneration shield saves the artifact and prevents the damage")
            .battlefield(P1, &[Card::Plains, Prop::ColorlessCreature])
            .hand(P1, &[Prop::Regeneration])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.casts(Prop::Regeneration),
                THEM.targets(Prop::ColorlessCreature),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.tapped(Prop::ColorlessCreature, 1),
                THEM.life(20),
            ]),
        before_transform("Destroying a stolen artifact damages its controller")
            .interaction(&[Card::ControlMagic])
            .battlefield(
                P0,
                &[
                    DESERTER,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::ColorlessCreature])
            .hand(P0, &[Card::ControlMagic])
            .actions(&[
                ME.casts(Card::ControlMagic),
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                ME.controls(Prop::ColorlessCreature, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
                ME.life(17),
                THEM.life(20),
            ]),
        Scenario::new("Destroying an artifact token deals damage to its controller")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .interaction(&[RAGAVAN])
            .permanents(P0, &[Permanent::new(DESERTER).tapped()])
            .battlefield(P1, &[RAGAVAN])
            .library(P0, &[Card::Island; 2])
            .actions(&[
                THEM.attacks_with(RAGAVAN),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.controls(TREASURE_TOKEN, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.controls(TREASURE_TOKEN, 0),
                THEM.life(17),
            ]),
        Scenario::new("Copying the Ransacker does not trigger artifact destruction")
            .interaction(&[Card::PhantasmalImage])
            .permanents(P0, &[Permanent::new(DESERTER).transformed()])
            .battlefield(P0, &[Card::Island; 2])
            .hand(P0, &[Card::PhantasmalImage])
            .battlefield(P1, &[Prop::ColorlessCreature])
            .actions(&[
                ME.casts(Card::PhantasmalImage),
                Resolve,
                ME.picks_up_to(RANSACKER),
                ME.controls(RANSACKER, 2),
                stack(0),
                THEM.controls(Prop::ColorlessCreature, 1),
            ]),
        Scenario::new("One spell from the opponent keeps the Deserter on its front face")
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[DESERTER])
            .hand(P1, &[Prop::ColorlessCreature])
            .actions(&[
                THEM.casts(Prop::ColorlessCreature),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                stack(0),
                ME.controls(DESERTER, 1),
            ]),
        Scenario::new("Two spells cast by the opponent transform the Ransacker back")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(DESERTER).transformed()])
            .hand(P1, &[Prop::ColorlessCreature; 2])
            .actions(&[
                THEM.casts(Prop::ColorlessCreature),
                Resolve,
                THEM.casts(Prop::ColorlessCreature),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls(DESERTER, 1),
            ]),
        Scenario::new("One spell from each player keeps the Ransacker on its back face")
            .at(1, P0, TurnStep::PostcombatMain)
            .permanents(P0, &[Permanent::new(DESERTER).transformed()])
            .battlefield(P1, &[Card::Swamp; 3])
            .hand(P0, &[Prop::ColorlessCreature])
            .hand(P1, &[Prop::FlashCreature])
            .actions(&[
                ME.casts(Prop::ColorlessCreature),
                THEM.casts(Prop::FlashCreature),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                stack(0),
                ME.controls(RANSACKER, 1),
            ]),
    ];
}
