// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherseed Totem {3}
//! Artifact
//!
//! {T}: Add {G}.
//! {2}{G}{G}{G}: This artifact becomes a 5/3 green Treefolk artifact creature with trample until
//! end of turn.
//! When this artifact is put into a graveyard from the battlefield, if it was a creature, return
//! this card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatherseedTotem
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::mana(mana("{2}{G}{G}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Treefolk),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(Objects::TriggeredOn, creature()))
            .effect(&return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Naturalizing an animated Weatherseed Totem returns it to hand")
                .interaction(&[Card::Naturalize])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::WeatherseedTotem,
                    ],
                )
                .hand(P0, &[Card::Naturalize])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::WeatherseedTotem, 1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::Naturalize),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::WeatherseedTotem),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::WeatherseedTotem),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Naturalize),
                        count: 1,
                    }),
                ]),
        ];
}
