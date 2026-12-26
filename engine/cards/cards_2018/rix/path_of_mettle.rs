// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Mettle {R}{W}
//! Legendary Enchantment
//!
//! When Path of Mettle enters, it deals 1 damage to each creature that doesn't have first strike,
//! double strike, vigilance, or haste.
//! Whenever you attack with at least two creatures that have first strike, double strike,
//! vigilance, and/or haste, transform Path of Mettle.
//!
//! Metzali, Tower of Triumph
//! Legendary Land
//!
//! (Transforms from Path of Mettle.)
//! {T}: Add one mana of any color.
//! {1}{R}, {T}: Metzali deals 2 damage to each opponent.
//! {2}{W}, {T}: Choose a creature at random that attacked this turn. Destroy that creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FOUR_KEYWORDS: Filter = Filter::AnyOf(&[
    Filter::Keywords(Keywords::FIRST_STRIKE),
    Filter::Keywords(Keywords::DOUBLE_STRIKE),
    Filter::Keywords(Keywords::VIGILANCE),
    Filter::Keywords(Keywords::HASTE),
]);

pub static CARD: CardDef = card_with_shape(
    Card::PathOfMettle,
    PrintedShape::PathOfMettle,
    &[
        Printed::PathOfMettle.abilities(&[
            when_enters(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&FOUR_KEYWORDS),
                ]))),
                amount: Amount::Fixed(1),
            }),
            Ability::triggered(&Trigger::attack_with(
                Players::You,
                Filter::All(&[Filter::Types(Types::CREATURE), FOUR_KEYWORDS]),
                Declared::at_least(2),
            ))
            .effect(&transform(this())),
        ]),
        Printed::MetzaliTowerOfTriumph.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP])).effect(
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(2),
                },
            ),
            Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP])).effect(&sequence(&[
                choose_at_random(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AttackedThisTurn,
                ]))),
                destroy(those()),
            ])),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PATH: &str = Card::PathOfMettle;
    const METZALI: &str = "Metzali, Tower of Triumph";
    const ANGEL: &str = Card::SerraAngel;
    const GOBLIN: &str = Card::RagingGoblin;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Path of Mettle's enters damage spares creatures with a listed keyword")
            .battlefield(P0, &[GOBLIN, Card::Mountain, Card::Plains])
            .battlefield(P1, &[BEAR])
            .hand(P0, &[PATH])
            .actions(&[
                ME.casts(PATH),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, BEAR, 1),
                ME.controls(GOBLIN, 1),
            ]),
        Scenario::new("Path of Mettle transforms when two keyword creatures attack")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[PATH, ANGEL, GOBLIN])
            .actions(&[
                ME.attacks_with(ANGEL),
                ME.attacks_with(GOBLIN),
                Resolve,
                ME.controls(METZALI, 1),
            ]),
    ];
}
