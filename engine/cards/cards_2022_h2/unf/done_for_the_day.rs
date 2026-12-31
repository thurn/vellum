// Generated from the card store by `just card header`: notes go below the end marker.
//! Done for the Day {2}{G}
//! Enchantment
//!
//! At the beginning of your end step, if you control an Employee, a Performer, or a Robot, you may
//! get {TK} or create a Treasure token. If you control all three, you may put a sticker on a
//! nonland permanent you own.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const EMPLOYEE: &[Filter] = &[
    Filter::Subtype(Subtype::Employee),
    Filter::Whose(&Players::You),
];
const EMPLOYEES: Objects = permanents(Filter::All(EMPLOYEE));
const PERFORMER: &[Filter] = &[
    Filter::Subtype(Subtype::Performer),
    Filter::Whose(&Players::You),
];
const PERFORMERS: Objects = permanents(Filter::All(PERFORMER));
const ROBOT: &[Filter] = &[
    Filter::Subtype(Subtype::Robot),
    Filter::Whose(&Players::You),
];
const ROBOTS: Objects = permanents(Filter::All(ROBOT));

const ANY_OF_THREE: &[Filter] = &[
    Filter::Subtype(Subtype::Employee),
    Filter::Subtype(Subtype::Performer),
    Filter::Subtype(Subtype::Robot),
];
const ANY_OF_THEM_FILTER: &[Filter] = &[Filter::AnyOf(ANY_OF_THREE), Filter::Whose(&Players::You)];
const ANY_OF_THEM: Objects = permanents(Filter::All(ANY_OF_THEM_FILTER));

pub static CARD: CardDef = Printed::DoneForTheDay
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&exists(&ANY_OF_THEM))
            .effect(&sequence(&[
                may(
                    you(),
                    &one_of(&[
                        add_player_counters(you(), CounterKind::Ticket, 1),
                        create_tokens(you(), &TREASURE, 1),
                    ]),
                ),
                if_then(
                    Condition::All(&[exists(&EMPLOYEES), exists(&PERFORMERS), exists(&ROBOTS)]),
                    &may_put_sticker(nonland_permanent_you_own()),
                ),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("one changeling counts as all three types")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[Card::AmoeboidChangeling])
            .battlefield(P0, &[Card::DoneForTheDay, Card::AmoeboidChangeling])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.picks_up_to(Card::AmoeboidChangeling),
                ME.puts_sticker(0, 3),
                ME.player_counters(CounterKind::Ticket, 1),
            ]),
        Scenario::new("with none of the three types nothing triggers")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::DoneForTheDay, Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::End),
                stack(0),
                ME.player_counters(CounterKind::Ticket, 0),
            ]),
    ];
}
