// Generated from the card store by `just card header`: notes go below the end marker.
//! Peter Parker {1}{W}
//! Legendary Creature — Human Scientist Hero, 0/1
//!
//! When Peter Parker enters, create a 2/1 green Spider creature token with reach.
//! {1}{G}{W}{U}: Transform Peter Parker. Activate only as a sorcery.
//!
//! Amazing Spider-Man {1}{G}{W}{U}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Vigilance, reach
//! Each legendary spell you cast that's one or more colors has web-slinging {G}{W}{U}. (You may
//! cast a spell for its web-slinging cost if you also return a tapped creature you control to its
//! owner's hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Peter Parker // Amazing Spider-Man
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = card_with_shape(
    Card::PeterParker,
    PrintedShape::PeterParker,
    &[
        Printed::PeterParker.abilities(&[
            when_enters(&create_tokens(you(), &SPIDER, 1)),
            Ability::activated(Cost::mana(mana("{1}{G}{W}{U}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::AmazingSpiderMan
            .keywords(Keywords::VIGILANCE.union(Keywords::REACH))
            .abilities(&[Ability::rule_change(&RuleChange::spells_have(
                Players::You,
                Filter::All(&[Filter::Supertypes(Supertypes::LEGENDARY), Filter::Colored]),
                CostKeyword::WebSlinging,
                mana("{G}{W}{U}"),
            ))]),
    ],
)
.creating(&[&SPIDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PETER: &str = Card::PeterParker;

    /// His name with the back face up.
    const AMAZING: &str = "Amazing Spider-Man";
    const SENGIR: &str = Card::GrandmotherSengir;
    const SCARLET: &str = Card::ScarletSpiderBenReilly;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Peter Parker enters with a 2/1 Spider")
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[PETER])
            .actions(&[
                ME.casts(PETER),
                Resolve,
                Resolve,
                ME.token_pt("Spider Token", 2, 1),
            ]),
        Scenario::new("Peter Parker transforms into a 4/4")
            .battlefield(
                P0,
                &[
                    PETER,
                    Card::Forest,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[ME.activates(PETER, 1), Resolve, ME.pt(AMAZING, 4, 4)]),
        // Only his controller's spells have web-slinging: the opponent's three lands can't pay
        // Grandmother Sengir's {4}{B}, only another Grizzly Bears.
        Scenario::new("an opponent's legendary spell has no web-slinging")
            .interaction(&[SENGIR])
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(PETER).transformed()])
            .battlefield(P1, &[Card::Forest, Card::Plains, Card::Island])
            .permanents(P1, &[Permanent::new(Card::GrizzlyBears).tapped()])
            .hand(P1, &[SENGIR, Card::GrizzlyBears])
            .actions(&[Action::assert(Assertion::CastAvailable {
                player: P1,
                zone: Zone::Hand,
                card: SENGIR,
                available: false,
            })]),
        // The permanent that gives web-slinging may be the creature returned for it. Its face up
        // costs {1}{G}{W}{U}, so Scarlet Spider, who counts a web-slinging he was given as he
        // does his own, enters with four counters.
        Scenario::new("Amazing Spider-Man is returned for the web-slinging he gives")
            .interaction(&[SCARLET])
            .battlefield(P0, &[Card::Forest, Card::Plains, Card::Island])
            .permanents(P0, &[Permanent::new(PETER).transformed().tapped()])
            .hand(P0, &[SCARLET])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SCARLET,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_keyed(0),
                },
                Resolve,
                ME.has(Zone::Hand, PETER, 1),
                ME.counters(SCARLET, CounterKind::PlusOne, 4),
                ME.pt(SCARLET, 8, 7),
            ]),
    ];
}
