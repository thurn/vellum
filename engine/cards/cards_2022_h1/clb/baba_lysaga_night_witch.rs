// Generated from the card store by `just card header`: notes go below the end marker.
//! Baba Lysaga, Night Witch {1}{B}{G}
//! Legendary Creature — Human Warlock, 3/3
//!
//! {T}, Sacrifice up to three permanents: If there were three or more card types among the
//! sacrificed permanents, each opponent loses 3 life, you gain 3 life, and you draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BabaLysagaNightWitch
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_up_to(Filter::Any, 3),
    ]))
    .effect(&if_then(
        Condition::Compare(
            Amount::CardTypesAmong(&Objects::Paid(CostAction::Sacrifice)),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
        &sequence(&[
            lose_life(each_opponent(), 3),
            gain_life(you(), 3),
            draw(you(), 3),
        ]),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BABA: &str = Card::BabaLysagaNightWitch;
    const TREASURE: &str = "Treasure Token";
    /// The card whose Treasure the scenarios with a token use.
    const KALAIN: &str = Card::KalainReclusivePainter;

    pub const SCENARIOS: &[Scenario] = &[
        // An artifact creature and a land are three card types between them.
        Scenario::new("three card types among two permanents drain and draw")
            .battlefield(P0, &[BABA, Card::Ornithopter, Card::Island])
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(BABA, 0),
                ME.picks_up_to(Card::Ornithopter),
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                Resolve,
                ME.life(23),
                THEM.life(17),
                ME.has(Zone::Hand, Card::Swamp, 3),
            ]),
        // Two creatures and a land: three permanents but two card types.
        Scenario::new("two card types among three permanents do nothing")
            .battlefield(
                P0,
                &[BABA, Prop::Vanilla, Prop::GreenCreature, Card::Island],
            )
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(BABA, 0),
                ME.picks_up_to(Prop::Vanilla),
                ME.picks_up_to(Prop::GreenCreature),
                ME.picks_up_to(Card::Island),
                Resolve,
                ME.life(20),
                THEM.life(20),
                ME.has(Zone::Hand, Card::Swamp, 0),
                ME.has(Zone::Graveyard, Card::Island, 1),
            ]),
        // "Up to three" may be none, and the ability still resolves.
        Scenario::new("with nothing sacrificed the ability does nothing")
            .battlefield(P0, &[BABA, Card::Island])
            .actions(&[
                ME.activates(BABA, 0),
                ME.done_picking(),
                Resolve,
                ME.life(20),
                THEM.life(20),
                ME.controls(Card::Island, 1),
            ]),
        // A token's card types count, since it is a permanent as it is sacrificed.
        Scenario::new("a token's card type counts")
            .permanents(
                P0,
                &[
                    Permanent::new(BABA),
                    Permanent::new(Card::Island),
                    Permanent::new(Prop::Vanilla),
                    Permanent::token(TREASURE),
                ],
            )
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[KALAIN])
            .interaction(&[KALAIN])
            .actions(&[
                ME.activates(BABA, 0),
                ME.picks_up_to(TREASURE),
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(Prop::Vanilla),
                Resolve,
                ME.life(23),
                THEM.life(17),
                ME.has(Zone::Hand, Card::Swamp, 3),
            ]),
        // She is one of the permanents she may sacrifice, and her card type counts.
        Scenario::new("she may sacrifice herself")
            .permanents(
                P0,
                &[
                    Permanent::new(BABA),
                    Permanent::new(Card::Island),
                    Permanent::token(TREASURE),
                ],
            )
            .library(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[KALAIN])
            .interaction(&[KALAIN])
            .actions(&[
                ME.activates(BABA, 0),
                ME.picks_up_to(BABA),
                ME.picks_up_to(Card::Island),
                ME.picks_up_to(TREASURE),
                Resolve,
                ME.has(Zone::Graveyard, BABA, 1),
                ME.life(23),
                THEM.life(17),
                ME.has(Zone::Hand, Card::Swamp, 3),
            ]),
        Scenario::new("Baba Lysaga may sacrifice an animated Mishra's Factory as three card types")
            .interaction(&[Card::MishrasFactory])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::BabaLysagaNightWitch, Card::MishrasFactory])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::MishrasFactory, 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::BabaLysagaNightWitch, 0),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::MishrasFactory),
                Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::MishrasFactory),
                    count: 1,
                }),
            ]),
    ];
}
