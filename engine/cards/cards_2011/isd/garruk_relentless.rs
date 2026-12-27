// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk Relentless {3}{G}
//! Legendary Planeswalker — Garruk, loyalty 3
//!
//! When Garruk has two or fewer loyalty counters on him, transform him.
//! 0: Garruk deals 3 damage to target creature. That creature deals damage equal to its power to
//! him.
//! 0: Create a 2/2 green Wolf creature token.
//!
//! Garruk, the Veil-Cursed
//! Legendary Planeswalker — Garruk
//!
//! +1: Create a 1/1 black Wolf creature token with deathtouch.
//! −1: Sacrifice a creature. If you do, search your library for a creature card, reveal it, put it
//! into your hand, then shuffle.
//! −3: Creatures you control gain trample and get +X/+X until end of turn, where X is the number of
//! creature cards in your graveyard.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Garruk Relentless // Garruk, the Veil-Cursed
static WOLF: CardDef = Token::WolfTokenG.card();
static DEATHTOUCH_WOLF: CardDef = Token::WolfTokenB.keywords(Keywords::DEATHTOUCH).card();

const CREATURE_CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = card_with_shape(
    Card::GarrukRelentless,
    PrintedShape::GarrukRelentless,
    &[
        Printed::GarrukRelentless.abilities(&[
            Ability::triggered(&Trigger::state(&Condition::Compare(
                Amount::Counters(this(), CounterKind::Loyalty),
                Comparison::AtMost,
                Amount::Fixed(2),
            )))
            .effect(&transform(this())),
            Ability::activated(Cost::loyalty(0))
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(3),
                    },
                    damage_from(
                        target(),
                        &Recipients::Permanents(this()),
                        Amount::Power(target()),
                    ),
                ])),
            Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &WOLF, 1)),
        ]),
        Printed::GarrukTheVeilCursed.abilities(&[
            Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &DEATHTOUCH_WOLF, 1)),
            Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
                sacrifice_chosen(you(), creature(), 1),
                if_then(if_you_do(), &search(you(), creature(), Found::RevealToHand)),
            ])),
            Ability::activated(Cost::loyalty(-3))
                .where_x()
                .effect(&modify(
                    permanents(creature_you_control()),
                    &[
                        Modification::AddKeywords(Keywords::TRAMPLE),
                        Modification::plus_pt_by(&CREATURE_CARDS, &CREATURE_CARDS),
                    ],
                    Duration::EndOfTurn,
                )),
        ]),
    ],
)
.creating(&[&WOLF, &DEATHTOUCH_WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARRUK: &str = Card::GarrukRelentless;

    pub const SCENARIOS: &[Scenario] = &[
        // Damage removes the loyalty, which the trigger must notice as it does a loyalty cost.
        Scenario::new("Garruk transforms after the creature he damages removes his loyalty")
            .hand(P0, &[GARRUK])
            .battlefield(P0, &[Card::Forest; 4])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.casts(GARRUK),
                Resolve,
                ME.has_loyalty(GARRUK, 3),
                ME.activates(GARRUK, 1),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                stack(1),
                Resolve,
                ME.has_loyalty("Garruk, the Veil-Cursed", 1),
            ]),
    ];
}
