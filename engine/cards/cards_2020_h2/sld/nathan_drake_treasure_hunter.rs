// Generated from the card store by `just card header`: notes go below the end marker.
//! Nathan Drake, Treasure Hunter {U}{B}{R}
//! Legendary Creature — Human Rogue, 3/2
//!
//! First strike
//! You may spend mana as though it were mana of any color to cast spells you don't own or to
//! activate abilities of permanents you control but don't own.
//! Whenever Nathan Drake attacks, exile the top card of each player's library. You may cast a spell
//! from among those cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_UNOWNED_WITH_ANY_COLOR: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::SpendAsAnyColorToCast(Filter::Not(&Filter::OwnedByController)),
    when: When::AsUsual,
};

static ACTIVATE_UNOWNED_WITH_ANY_COLOR: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::SpendAsAnyColor(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Not(&Filter::Owned(&Players::You)),
    ])),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::NathanDrakeTreasureHunter
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::rule_change(&CAST_UNOWNED_WITH_ANY_COLOR),
        Ability::rule_change(&ACTIVATE_UNOWNED_WITH_ANY_COLOR),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            exile(top_of_library(&Players::EachPlayer, 1)),
            Effect::MayCast {
                player: you(),
                card: those(),
                terms: &CastTerms::PLAIN,
                free_below: None,
                copy: false,
                any_number: false,
                face: CastFace::Up,
                within_x: false,
                instead: None,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NATHAN: &str = Card::NathanDrakeTreasureHunter;
    const THREATEN: &str = Card::ActOfTreason;
    /// "Cycling—Pay 2 life", so its holder always has something to do.
    const WRAITH: &str = Card::StreetWraith;
    const SWAMP: &str = Card::Swamp;
    const FOREST: &str = Card::Forest;
    const MOUNTAIN: &str = Card::Mountain;
    const ROOTWALLA: &str = Card::BaskingRootwalla;

    /// Casts `card` from the offer of the trigger, for its mana cost.
    const fn casts_offered(card: &'static str) -> Action {
        ME.answers(
            DecisionKind::CastOffer,
            Pick::Cast {
                card,
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nathan Drake casts an opponent's card with mana of any color")
            .battlefield(P0, &[NATHAN, SWAMP, SWAMP])
            .library(P0, &[SWAMP, SWAMP])
            .library(P1, &[Prop::GreenCreature, FOREST])
            .actions(&[
                ME.attacks_with(NATHAN),
                Resolve,
                ME.has(Zone::Exile, SWAMP, 1),
                casts_offered(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Nathan Drake's own cards still take mana of their colors")
            .interaction(&[WRAITH])
            .battlefield(P0, &[NATHAN, SWAMP, SWAMP])
            .hand(P0, &[Prop::GreenCreature, WRAITH])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: Prop::GreenCreature,
                available: false,
            })]),
        Scenario::new("Nathan Drake casts one of the cards he exiled and leaves the others")
            .seats(3)
            .battlefield(P0, &[NATHAN, SWAMP, SWAMP, SWAMP, SWAMP])
            .library(P0, &[SWAMP, SWAMP])
            .library(P1, &[Prop::GreenCreature, FOREST])
            .library(P2, &[Prop::Vanilla, FOREST])
            .actions(&[
                ME.attacks_with(NATHAN),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                Resolve,
                casts_offered(Prop::Vanilla),
                stack(1),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Exile, Prop::GreenCreature, 1),
            ]),
        Scenario::new("Nathan Drake activates a stolen creature with mana of any color")
            .interaction(&[THREATEN, ROOTWALLA])
            .battlefield(P0, &[NATHAN, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ROOTWALLA])
            .hand(P0, &[THREATEN])
            .actions(&[
                ME.casts(THREATEN),
                ME.targets(ROOTWALLA),
                Resolve,
                ME.activates(ROOTWALLA, 0),
                Resolve,
                ME.pt(ROOTWALLA, 3, 3),
            ]),
        Scenario::new("Nathan Drake's own creature still takes mana of its color")
            .interaction(&[ROOTWALLA, WRAITH])
            .battlefield(P0, &[NATHAN, SWAMP, SWAMP, ROOTWALLA])
            .hand(P0, &[WRAITH])
            .actions(&[ME.can_activate(ROOTWALLA, false)]),
        Scenario::new("Nathan Drake may cast none of the cards")
            .battlefield(P0, &[NATHAN, SWAMP, SWAMP])
            .library(P0, &[SWAMP, SWAMP])
            .library(P1, &[Prop::GreenCreature, FOREST])
            .actions(&[
                ME.attacks_with(NATHAN),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                stack(0),
                THEM.has(Zone::Exile, Prop::GreenCreature, 1),
            ]),
    ];
}
