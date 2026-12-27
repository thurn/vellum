// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Gideon {2}{W}
//! Legendary Enchantment
//!
//! When Oath of Gideon enters, create two 1/1 white Kor Ally creature tokens.
//! Each planeswalker you control enters with an additional loyalty counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oath of Gideon
static KOR_ALLY: CardDef = Token::KorAllyToken.card();

/// "Each planeswalker you control", as it would exist on the battlefield.
static YOUR_PLANESWALKERS: Filter = Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::OathOfGideon
    .abilities(&[
        when_enters(&create_tokens(you(), &KOR_ALLY, 2)),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &YOUR_PLANESWALKERS,
            CounterKind::Loyalty,
            &Amount::Fixed(1),
        )),
    ])
    .card()
    .creating(&[&KOR_ALLY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OATH: &str = Card::OathOfGideon;
    const WALKER: &str = Card::GideonAllyOfZendikar;
    const BLADE: &str = Card::GideonBlackblade;
    const PLAINS: &str = Card::Plains;
    const SWAMP: &str = Card::Swamp;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two Oaths of Gideon each add a loyalty counter")
            .interaction(&[Card::MirrorBox, WALKER])
            .battlefield(
                P0,
                &[OATH, OATH, Card::MirrorBox, PLAINS, PLAINS, PLAINS, PLAINS],
            )
            .hand(P0, &[WALKER])
            .actions(&[ME.casts(WALKER), Resolve, ME.has_loyalty(WALKER, 6)]),
        // CR 616.1: the counters are one sum before an effect that doubles them applies.
        Scenario::new("Doubling Season doubles the loyalty and Oath of Gideon's counter")
            .interaction(&[Card::DoublingSeason, WALKER])
            .battlefield(
                P0,
                &[OATH, Card::DoublingSeason, PLAINS, PLAINS, PLAINS, PLAINS],
            )
            .hand(P0, &[WALKER])
            .actions(&[ME.casts(WALKER), Resolve, ME.has_loyalty(WALKER, 10)]),
        // It is a creature on your turn, so Solemnity stops every counter, loyalty too.
        Scenario::new("Solemnity leaves an entering planeswalker creature with no loyalty")
            .interaction(&[Card::Solemnity, BLADE])
            .battlefield(P0, &[OATH, Card::Solemnity, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[BLADE])
            .actions(&[ME.casts(BLADE), Resolve, ME.has(Zone::Graveyard, BLADE, 1)]),
        Scenario::new("Oath of Gideon adds nothing to an opponent's planeswalker")
            .interaction(&[WALKER])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[OATH])
            .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
            .hand(P1, &[WALKER])
            .actions(&[THEM.casts(WALKER), Resolve, THEM.has_loyalty(WALKER, 4)]),
        // CR 614.12: the Oath is not on the battlefield yet as the planeswalker enters.
        Scenario::new("Oath of Gideon returning beside a planeswalker adds nothing to it")
            .interaction(&[Card::EerieUltimatum, WALKER])
            .battlefield(P0, &[PLAINS, PLAINS, SWAMP, SWAMP, SWAMP, FOREST, FOREST])
            .hand(P0, &[Card::EerieUltimatum])
            .graveyard(P0, &[OATH, WALKER])
            .actions(&[
                ME.casts(Card::EerieUltimatum),
                Resolve,
                ME.picks_up_to(OATH),
                ME.picks_up_to(WALKER),
                ME.has_loyalty(WALKER, 4),
                ME.controls("Kor Ally Token", 0),
                Resolve,
                ME.controls("Kor Ally Token", 2),
                ME.counters("Kor Ally Token", CounterKind::Loyalty, 0),
            ]),
        // Only the planeswalker's controller matters, not its owner.
        Scenario::new("A planeswalker cast from an opponent's library gets the counter")
            .interaction(&[Card::GontiLordOfLuxury, WALKER])
            .battlefield(
                P0,
                &[
                    OATH, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, PLAINS, PLAINS, PLAINS,
                ],
            )
            .battlefield(P1, &[OATH])
            .hand(P0, &[Card::GontiLordOfLuxury])
            .library(P1, &[WALKER, FOREST, FOREST, FOREST, FOREST])
            .actions(&[
                ME.casts(Card::GontiLordOfLuxury),
                Resolve,
                Resolve,
                ME.picks(WALKER),
                ME.casts(WALKER),
                Resolve,
                ME.has_loyalty(WALKER, 5),
            ]),
    ];
}
