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

    const POOL: &str = Card::BottomlessPoolLockerRoom;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mindreaver counters a Room spell named like a card it exiled")
                .interaction(&[Card::Twiddle, POOL])
                .battlefield(
                    P0,
                    &[
                        Card::Mindreaver,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[POOL, Card::Twiddle])
                .library(P0, &[POOL, Card::Island, Card::Island, Card::Island])
                .actions(&[
                    ME.casts(Card::Twiddle),
                    ME.targets(Card::Mindreaver),
                    ME.targets_player(ME),
                    Resolve,
                    Resolve,
                    ME.no(),
                    ME.casts(POOL),
                    ME.activates(Card::Mindreaver, 1),
                    Resolve,
                    ME.has(Zone::Graveyard, POOL, 1),
                    ME.has(Zone::Battlefield, POOL, 0),
                ]),
        ];
}
