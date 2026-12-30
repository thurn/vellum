// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilt in the Heat {2}{R}{W}
//! Instant
//!
//! This spell costs {2} less to cast if one or more cards left your graveyard this turn.
//! Wilt in the Heat deals 5 damage to target creature. If that creature would die this turn, exile
//! it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WiltInTheHeat
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
                exile_instead_if_dies_this_turn(target()),
            ])),
    ])
    .wordings(&[
        Wording::of(0).says_one_or_more(),
        Wording::of(1).refers(&[
            (1, Reference::That(ReferenceNoun::Creature)),
            (2, Reference::It),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILT: &str = Card::WiltInTheHeat;
    const SALVAGE: &str = Card::SoulSalvage;
    const CREMATE: &str = Card::Cremate;
    const TARGET: &str = Prop::GreenCreature;
    const FIRST: &str = Prop::Vanilla;
    const SECOND: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two cards leaving your graveyard at once take {2} off")
            .interaction(&[SALVAGE])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[TARGET])
            .graveyard(P0, &[FIRST, SECOND])
            .hand(P0, &[SALVAGE, WILT])
            .actions(&[
                ME.casts(SALVAGE),
                ME.target_count(2),
                ME.targets(FIRST),
                Resolve,
                ME.casts(WILT),
                Resolve,
                THEM.has(Zone::Exile, TARGET, 1),
            ]),
        Scenario::new("a card leaving an opponent's graveyard takes nothing off")
            .interaction(&[CREMATE])
            .battlefield(P0, &[Card::Swamp, Card::Mountain, Card::Plains])
            .battlefield(P1, &[TARGET])
            .graveyard(P1, &[FIRST])
            .hand(P0, &[CREMATE, WILT])
            .actions(&[
                ME.casts(CREMATE),
                Resolve,
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: WILT,
                    available: false,
                }),
            ]),
    ];
}
