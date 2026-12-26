// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza Assembles the Titans {3}{W}{W}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — Scry 4, then you may reveal the top card of your library. If a planeswalker card is revealed
//! this way, put it into your hand.
//! II — You may put a planeswalker card with mana value 6 or less from your hand onto the
//! battlefield.
//! III — You may activate the loyalty abilities of planeswalkers you control twice this turn rather
//! than only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may activate the loyalty abilities of planeswalkers you control twice this turn rather than
/// only once."
static TWICE_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: permanents(Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()])),
        rule: PermanentRule::ActivateLoyaltyTwice,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::UrzaAssemblesTheTitans
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            scry(you(), 4),
            may(you(), &reveal(top_of_library(&you(), 1))),
            if_then(
                Condition::Is(those(), Filter::Types(Types::PLANESWALKER)),
                &return_to_hand(those()),
            ),
        ])),
        Ability::chapter(2).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[Filter::Types(Types::PLANESWALKER), mana_value_at_most(6)]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
        Ability::chapter(3).effect(&change_rule(&TWICE_THIS_TURN, Duration::EndOfTurn)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const URZA: &str = Card::UrzaAssemblesTheTitans;
    /// The planeswalker's "-1: Return target creature to its owner's hand."
    const BOUNCE: u8 = 2;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: the same ability may be activated twice. A planeswalker that enters after the
        // chapter ability resolved may too (see CR 611.2c), and only for that turn.
        Scenario::new("a planeswalker that enters after chapter III activates twice this turn")
            .hand(P0, &[URZA, Prop::Planeswalker])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Plains; 4])
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(URZA),
                Resolve,
                ME.starts_on_chapter(3),
                Resolve,
                ME.casts(Prop::Planeswalker),
                Resolve,
                ME.activates(Prop::Planeswalker, BOUNCE),
                ME.targets(Prop::Flier),
                Resolve,
                ME.can_activate(Prop::Planeswalker, true),
                ME.activates(Prop::Planeswalker, BOUNCE),
                Resolve,
                ME.has_loyalty(Prop::Planeswalker, 1),
                ME.can_activate(Prop::Planeswalker, false),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(Prop::Planeswalker, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.no(),
                ME.can_activate(Prop::Planeswalker, false),
            ]),
    ];
}
