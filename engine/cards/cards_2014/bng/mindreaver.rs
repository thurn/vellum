// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindreaver {U}{U}
//! Creature — Human Wizard, 2/1
//!
//! Heroic — Whenever you cast a spell that targets this creature, exile the top three cards of
//! target player's library.
//! {U}{U}, Sacrifice this creature: Counter target spell with the same name as a card exiled with
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mindreaver
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .target(&TargetSpec::player())
            .effect(&exile_linked(top_of_library(&target_player(), 3))),
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::SameNameAs(&Objects::ExiledWithThis),
            ))
            .effect(&counter(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mindreaver counters a namesake of a card it exiled")
                .interaction(&[Card::GiantGrowth, BEARS])
                .battlefield(
                    P0,
                    &[
                        Card::Mindreaver,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::GiantGrowth, BEARS])
                .library(P0, &[BEARS, Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::GiantGrowth),
                    ME.targets_player(ME),
                    Resolve,
                    Resolve,
                    ME.casts(BEARS),
                    ME.activates(Card::Mindreaver, 0),
                    Resolve,
                    ME.has_cards(Zone::Graveyard, 3),
                ]),
        ];
}
