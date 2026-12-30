// Generated from the card store by `just card header`: notes go below the end marker.
//! Jacob Hauken, Inspector {1}{U}
//! Legendary Creature — Human Advisor, 0/2
//!
//! {T}: Draw a card, then exile a card from your hand face down. You may look at that card for as
//! long as it remains exiled. You may pay {4}{U}{U}. If you do, transform Jacob Hauken.
//!
//! Hauken's Insight
//! Legendary Enchantment
//!
//! At the beginning of your upkeep, exile the top card of your library face down. You may look at
//! that card for as long as it remains exiled.
//! Once during each of your turns, you may play a land or cast a spell from among the cards exiled
//! with this permanent without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JacobHaukenInspector,
    PrintedShape::JacobHaukenInspector,
    &[
        Printed::JacobHaukenInspector
            .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
                draw(you(), 1),
                choose(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinkedSeenBy {
                        cards: those(),
                        viewer: you(),
                    },
                )),
                may_pay(you(), mana("{4}{U}{U}")),
                if_then(if_you_do(), &transform(this())),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
        Printed::HaukensInsight.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinkedSeenBy {
                        cards: top_of_library(&you(), 1),
                        viewer: you(),
                    },
                )),
            ),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::PlayExiledFreeOnceOnYourTurn,
                when: When::AsUsual,
            }),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JACOB: &str = Card::JacobHaukenInspector;
    const INSIGHT: &str = Card::HaukensInsight;
    const ELK: &str = Prop::Vanilla;
    const FLIER: &str = Prop::Flier;

    /// P0 casts `card` without paying its mana cost.
    const fn casts_free(card: &'static str) -> Action {
        Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::FREE,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Hauken's Insight casts a card that Jacob Hauken, Inspector exiled")
            .battlefield(
                P0,
                &[
                    JACOB,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[ELK])
            .actions(&[
                ME.activates(JACOB, 0),
                Resolve,
                ME.picks(ELK),
                ME.yes(),
                ME.has(Zone::Exile, ELK, 1),
                ME.controls(INSIGHT, 1),
                casts_free(ELK),
                Resolve,
                ME.controls(ELK, 1),
                ME.has(Zone::Exile, ELK, 0),
            ]),
        Scenario::new("Hauken's Insight casts one spell for nothing on each of your turns")
            .permanents(
                P0,
                &[Permanent::new(JACOB)
                    .transformed()
                    .exiled_with(&[ELK, FLIER])],
            )
            .hand(P0, &[Card::Island])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                casts_free(ELK),
                Resolve,
                ME.controls(ELK, 1),
                ME.has(Zone::Exile, FLIER, 1),
                // To pass or play the Island from hand, and not to cast the other card.
                ME.deciding(DecisionKind::Priority, 2),
                advance_to(3, TurnStep::PrecombatMain),
                casts_free(FLIER),
                Resolve,
                ME.controls(FLIER, 1),
            ]),
        Scenario::new("Hauken's Insight plays a land and then casts no spell that turn")
            .permanents(
                P0,
                &[Permanent::new(JACOB)
                    .transformed()
                    .exiled_with(&[Card::Swamp, ELK])],
            )
            .hand(P0, &[Prop::Equipment])
            .actions(&[
                ME.plays(Card::Swamp),
                ME.controls(Card::Swamp, 1),
                ME.has(Zone::Exile, ELK, 1),
                // To pass or cast the Equipment from hand, and not to cast the other card.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
