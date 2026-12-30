// Generated from the card store by `just card header`: notes go below the end marker.
//! Mike, the Dungeon Master {1}{G}{W}
//! Legendary Creature — Human, 2/2
//!
//! {2}, {T}: Choose target creature card in your graveyard that was put there from the battlefield
//! this turn. Return it to the battlefield tapped.
//! Partner—Friends forever (You can have two commanders if both have this ability.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MikeTheDungeonMaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::PutIntoGraveyardThisTurn {
                        from: Some(Zone::Battlefield),
                    },
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(target())
            })),
        Ability::commander_keyword(CommanderKeyword::FriendsForever),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MIKE: &str = Card::MikeTheDungeonMaster;

    pub const SCENARIOS: &[Scenario] = &[
        // A milled card came from the library, and the graveyard also has one from an earlier turn.
        Scenario::new("Mike returns a creature that died and not one that was milled")
            .interaction(&[Card::ThoughtScour, Card::Shock])
            .battlefield(
                P0,
                &[
                    MIKE,
                    Prop::Vanilla,
                    Card::Island,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .graveyard(P0, &[Prop::Flier])
            .library(
                P0,
                &[Prop::GreenCreature, Prop::GreenCreature, Card::Island],
            )
            .hand(P0, &[Card::ThoughtScour, Card::Shock])
            .actions(&[
                ME.casts(Card::ThoughtScour),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 2),
                ME.can_activate(MIKE, false),
                ME.casts(Card::Shock),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(MIKE, 0),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Mike returns nothing once its target has left the graveyard")
            .interaction(&[Card::Cremate, Card::Shock])
            .battlefield(
                P0,
                &[
                    MIKE,
                    Prop::Vanilla,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Swamp])
            .hand(P0, &[Card::Shock])
            .hand(P1, &[Card::Cremate])
            .library(P1, &[Card::Swamp])
            .actions(&[
                ME.casts(Card::Shock),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(MIKE, 0),
                THEM.casts(Card::Cremate),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
    ];
}
