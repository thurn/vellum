// Generated from the card store by `just card header`: notes go below the end marker.
//! Urabrask {2}{R}{R}
//! Legendary Creature — Phyrexian Praetor, 4/4
//!
//! First strike
//! Whenever you cast an instant or sorcery spell, Urabrask deals 1 damage to target opponent. Add
//! {R}.
//! {R}: Exile Urabrask, then return it to the battlefield transformed under its owner's control.
//! Activate only as a sorcery and only if you've cast three or more instant and/or sorcery spells
//! this turn.
//!
//! The Great Work
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — This Saga deals 3 damage to target opponent and each creature they control.
//! II — Create three Treasure tokens.
//! III — Until end of turn, you may cast instant and sorcery spells from any graveyard. If a spell
//! cast this way would be put into a graveyard, exile it instead. Exile this Saga, then return it
//! to the battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const INSTANT_OR_SORCERY: Filter = instant_or_sorcery();

pub static CARD: CardDef = card_with_shape(
    Card::Urabrask,
    PrintedShape::Urabrask,
    &[
        Printed::Urabrask
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, INSTANT_OR_SORCERY))
                    .target(&TargetSpec::opponent())
                    .effect(&sequence(&[
                        deal_damage_to(target_player(), 1),
                        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
                    ])),
                Ability::activated(Cost::mana(mana("{R}")))
                    .as_a_sorcery()
                    .only_if(&Condition::Compare(
                        Amount::Tally(
                            Players::You,
                            Tally::SpellsCastMatching(&INSTANT_OR_SORCERY),
                            Span::ThisTurn,
                        ),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ))
                    .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ]),
        Printed::TheGreatWork.abilities(&[
            Ability::chapter(1)
                .target(&TargetSpec::opponent())
                .effect(&Effect::DealDamage {
                    to: Recipients::Both(
                        target_player(),
                        permanents_controlled_by(&target_player(), creature()),
                    ),
                    amount: Amount::Fixed(3),
                }),
            Ability::chapter(2).effect(&create_tokens(you(), &TREASURE, 3)),
            Ability::chapter(3).effect(&sequence(&[
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::CastFromAnyGraveyard {
                            spells: INSTANT_OR_SORCERY,
                            exiled_instead: true,
                        },
                        when: When::AsUsual,
                    },
                    duration: Duration::EndOfTurn,
                },
                exile(this()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
        ]),
    ],
)
.creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Great Work chapter III lets you cast an instant from an opponent's graveyard and exiles it")
            .interaction(&[Card::LightningBolt])
            .at(1, P0, TurnStep::Draw)
            .battlefield(P0, &[Card::Mountain])
            .permanents(
                P0,
                &[Permanent::new(Card::Urabrask)
                    .transformed()
                    .counters(CounterKind::Lore, 2)],
            )
            .graveyard(P1, &[Card::LightningBolt])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(Card::Urabrask, 1),
                ME.casts(Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(16),
                THEM.has(Zone::Exile, Card::LightningBolt, 1),
            ]),
    ];
}
