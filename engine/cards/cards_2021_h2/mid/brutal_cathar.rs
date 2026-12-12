// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Cathar {2}{W}
//! Creature — Human Soldier Werewolf, 2/2
//!
//! Whenever this creature enters or transforms into Brutal Cathar, exile target creature an
//! opponent controls until this creature leaves the battlefield.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Moonrage Brute
//! Creature — Werewolf, 3/3
//!
//! First strike
//! Ward—Pay 3 life.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BrutalCathar,
    PrintedShape::BrutalCathar,
    &[
        Printed::BrutalCathar.abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::EntersOrTransformsInto,
                vellum_card::Subject::This,
            ))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&exile_until_this_leaves(target())),
            Ability::daybound(),
        ]),
        Printed::MoonrageBrute
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[
                Ability::ward(Cost::part(&CostPart::Life(3))),
                Ability::nightbound(),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CATHAR: &str = Card::BrutalCathar;
    const BRUTE: &str = "Moonrage Brute";

    /// The permanent with its night face up.
    const TRANSFORMED: Permanent = Permanent::new(CATHAR).transformed();

    /// The opponent's two creatures, which Brutal Cathar exiles one at a time.
    const fn facing(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Plains; 3])
            .hand(P0, &[CATHAR])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
    }

    /// The opponent holds a bounce spell and three Islands on their own turn, facing the
    /// night face.
    const fn warded(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .night()
            .permanents(P0, &[TRANSFORMED])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
    }

    pub const SCENARIOS: &[Scenario] = &[
        facing("It enters by day and exiles a creature")
            .day()
            .actions(&[
                ME.casts(CATHAR),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                THEM.controls(Prop::Flier, 1),
            ]),
        // CR 712.15: transforming leaves the same object on the battlefield, so the exile
        // lasts. Day returns after P0 casts two spells, and the second creature is exiled.
        facing("Night keeps the first creature exiled and day exiles a second")
            .day()
            .hand(
                P0,
                &[CATHAR, Prop::ColorlessCreature, Prop::ColorlessCreature],
            )
            .actions(&[
                ME.casts(CATHAR),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                it_is(TimeOfDay::Night),
                ME.controls(BRUTE, 1),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::Upkeep),
                it_is(TimeOfDay::Day),
                ME.controls(CATHAR, 1),
                Resolve,
                THEM.has(Zone::Exile, Prop::Flier, 1),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
        // The exiled creature comes back as the Cathar leaves, with no priority in between.
        facing("The exiled creature returns when Brutal Cathar leaves")
            .day()
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(CATHAR),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, CATHAR, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // If it leaves before its trigger resolves, the target is not exiled.
        facing("Brutal Cathar leaving before its trigger resolves exiles nothing")
            .day()
            .battlefield(
                P1,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(CATHAR),
                Resolve,
                ME.targets(Prop::Vanilla),
                THEM.casts(Prop::Removal),
                Resolve,
                stack(0),
                ME.has(Zone::Hand, CATHAR, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        warded("Paying 3 life to Moonrage Brute's ward lets the removal resolve").actions(&[
            THEM.casts(Prop::Removal),
            stack(2),
            Resolve,
            THEM.yes(),
            THEM.life(17),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, CATHAR, 1),
        ]),
        warded("Declining to pay life to Moonrage Brute's ward counters the removal").actions(&[
            THEM.casts(Prop::Removal),
            stack(2),
            Resolve,
            THEM.no(),
            THEM.life(20),
            stack(0),
            THEM.has(Zone::Graveyard, Prop::Removal, 1),
            ME.controls(BRUTE, 1),
        ]),
    ];
}
