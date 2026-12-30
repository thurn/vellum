// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Dressed to Kill {1}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 3
//!
//! +1: Add {R}. Chandra deals 1 damage to up to one target player or planeswalker.
//! +1: Exile the top card of your library. If it's red, you may cast it this turn.
//! −7: Exile the top five cards of your library. You may cast red spells from among them this turn.
//! You get an emblem with "Whenever you cast a red spell, this emblem deals X damage to any target,
//! where X is the amount of mana spent to cast that spell."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED: Filter = Filter::Colors(Colors::RED);

const RED_SPELL_CAST: Trigger = Trigger::casts(Players::You, RED);

pub static EMBLEM: CardDef = card(
    "Chandra, Dressed to Kill Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&RED_SPELL_CAST)
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(vellum_card::SpecIx::new(0)),
            amount: Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
        })])],
);

pub static CARD: CardDef = Printed::ChandraDressedToKill
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
                deal_damage_to_any_target(1),
            ])),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            if_then(
                Condition::CardIs(those(), RED),
                &permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.worded_this_turn(),
                ),
            ),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            exile(top_of_library(&you(), 5)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.spells(&RED).worded_this_turn(),
            ),
            get_emblem(you(), &EMBLEM),
        ])),
    ])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANDRA: &str = Card::ChandraDressedToKill;
    const FIRE_ICE: &str = Card::FireIce;
    const BOLT: &str = Card::LightningBolt;
    const PAINTER: &str = Card::PaintersServant;

    /// Chandra with enough loyalty for her last ability.
    const READY: &[Permanent] = &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 8)];

    const fn can_cast(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Exile,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a red spell from among the exiled cards makes the emblem deal damage")
            .interaction(&[BOLT])
            .permanents(P0, READY)
            .battlefield(P0, &[Card::Mountain, Card::Forest])
            .library(
                P0,
                &[
                    BOLT,
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.activates(CHANDRA, 2),
                Resolve,
                can_cast(Prop::GreenCreature, false),
                can_cast(BOLT, true),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
                Resolve,
                THEM.life(16),
            ]),
        // The spell is red when it is cast, though its card prints another color.
        Scenario::new("a blue creature that Painter's Servant makes red is cast as a red spell")
            .interaction(&[PAINTER])
            .hand(P0, &[PAINTER])
            .permanents(P0, READY)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(PAINTER),
                Resolve,
                ME.chooses_color(Colors::RED),
                ME.activates(CHANDRA, 2),
                Resolve,
                can_cast(Prop::Vanilla, true),
            ]),
        // A red and blue split card is red in exile, but each half is a spell of one color.
        Scenario::new("the blue half of a split card is not cast as a red spell")
            .interaction(&[FIRE_ICE])
            .permanents(P0, READY)
            .battlefield(P0, &[Card::Island, Card::Island])
            .library(
                P0,
                &[
                    FIRE_ICE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[ME.activates(CHANDRA, 2), Resolve, can_cast(FIRE_ICE, false)]),
    ];
}
