// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin, the Ineffable {6}
//! Legendary Planeswalker — Ugin, loyalty 4
//!
//! Colorless spells you cast cost {2} less to cast.
//! +1: Exile the top card of your library face down and look at it. Create a 2/2 colorless Spirit
//! creature token. When that token leaves the battlefield, put the exiled card into your hand.
//! −3: Destroy target permanent that's one or more colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenC.card();

/// "The exiled card": what the ability carries that is in exile. The token it also carries, or a
/// second one of them, is not.
const EXILED_CARD: Objects = Objects::Matching(&Objects::Carried, Filter::InZone(Zone::Exile));

pub static CARD: CardDef = Printed::UginTheIneffable
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colorless,
            SpellCost::Less(2),
        )),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownSeenBy {
                    cards: top_of_library(&Players::You, 1),
                    viewer: Players::You,
                },
            )),
            create_tokens(you(), &SPIRIT, 1),
            delay_with(3, Objects::And(&those(), &Objects::ExiledThisWay)),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Colored))
            .effect(&destroy(target())),
        // The delayed ability of the +1, about its token.
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Leaves,
                vellum_card::Subject::Carried(Filter::Token),
            )
            .next(),
        )
        .effect(&return_to_hand(EXILED_CARD)),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UGIN: &str = Card::UginTheIneffable;
    const SPIRIT_NAME: &str = "Spirit Token";
    const BOUNCE: &str = Card::Unsummon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the exiled card comes to hand as the Spirit leaves")
            .interaction(&[BOUNCE])
            .battlefield(P0, &[UGIN, Card::Island])
            .hand(P0, &[BOUNCE])
            .library(P0, &[Prop::Instant, Prop::Sorcery])
            .actions(&[
                ME.activates(UGIN, 1),
                Resolve,
                ME.controls(SPIRIT_NAME, 1),
                ME.has(Zone::Exile, Prop::Instant, 1),
                ME.has(Zone::Hand, Prop::Instant, 0),
                ME.casts(BOUNCE),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.has(Zone::Exile, Prop::Instant, 0),
            ]),
        Scenario::new("with two Spirits the first to leave returns the card and the other stays")
            .interaction(&[BOUNCE, Card::DoublingSeason])
            .battlefield(P0, &[UGIN, Card::DoublingSeason, Card::Island])
            .hand(P0, &[BOUNCE])
            .library(P0, &[Prop::Instant, Prop::Sorcery])
            .actions(&[
                ME.activates(UGIN, 1),
                Resolve,
                ME.controls(SPIRIT_NAME, 2),
                ME.casts(BOUNCE),
                ME.targets(SPIRIT_NAME),
                Resolve,
                Resolve,
                ME.controls(SPIRIT_NAME, 1),
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.has(Zone::Hand, Prop::Sorcery, 0),
            ]),
    ];
}
