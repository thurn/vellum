// Generated from the card store by `just card header`: notes go below the end marker.
//! Banon, the Returners' Leader {R}{W}
//! Legendary Creature — Human Cleric Rebel, 1/3
//!
//! Pray — Once during each of your turns, you may cast a creature spell from among cards in your
//! graveyard that were put there from anywhere other than the battlefield this turn.
//! Whenever you attack, you may pay {1} and discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature spell from among cards in your graveyard that were put there from anywhere other than
/// the battlefield this turn."
static NOT_FROM_THE_BATTLEFIELD: EachTurnAmong = EachTurnAmong {
    spells: creature(),
    cards: Filter::All(&[
        Filter::PutIntoGraveyardThisTurn { from: None },
        Filter::Not(&Filter::PutIntoGraveyardThisTurn {
            from: Some(Zone::Battlefield),
        }),
    ]),
};

pub static CARD: CardDef = Printed::BanonTheReturnersLeader
    .abilities(&[
        Ability::cast_from_graveyard_each_turn_among(&NOT_FROM_THE_BATTLEFIELD),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]),
            ),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Pray")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANON: &str = Card::BanonTheReturnersLeader;
    /// A creature spell for {0}.
    const CREATURE: &str = Prop::ColorlessCreature;
    const MURDER: &str = Card::Murder;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[BANON, ISLAND, ISLAND])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);

    const fn castable(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Graveyard,
            card: CREATURE,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("a creature discarded this turn is cast from the graveyard")
            .hand(P0, &[CREATURE])
            .actions(&[
                ME.passes(),
                ME.attacks_with(BANON),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, CREATURE, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(CREATURE),
                Resolve,
                ME.controls(CREATURE, 1),
            ]),
        // The copy in hand gives its owner something to decide in each of the next two.
        BASE.titled("a card that was in the graveyard before this turn is not")
            .hand(P0, &[CREATURE])
            .graveyard(P0, &[CREATURE])
            .actions(&[castable(false)]),
        BASE.titled("a creature that died this turn is not cast from the graveyard")
            .interaction(&[MURDER])
            .battlefield(P0, &[BANON, CREATURE, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[MURDER, CREATURE])
            .actions(&[
                ME.casts(MURDER),
                ME.targets(CREATURE),
                Resolve,
                ME.has(Zone::Graveyard, CREATURE, 1),
                castable(false),
            ]),
        BASE.titled("the discarded creature is out of reach on a later turn")
            .hand(P0, &[CREATURE])
            .actions(&[
                ME.passes(),
                ME.attacks_with(BANON),
                Resolve,
                ME.yes(),
                advance_to(3, TurnStep::PrecombatMain),
                castable(false),
            ]),
    ];
}
