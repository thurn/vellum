// Generated from the card store by `just card header`: notes go below the end marker.
//! Inalla, Archmage Ritualist {2}{U}{B}{R}
//! Legendary Creature — Human Wizard, 4/5
//!
//! Eminence — Whenever another nontoken Wizard you control enters, if Inalla is in the command zone
//! or on the battlefield, you may pay {1}. If you do, create a token that's a copy of that Wizard.
//! The token gains haste. Exile it at the beginning of the next end step.
//! Tap five untapped Wizards you control: Target player loses 7 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
use vellum_card::cost::{Chosen, Measure};

const ANOTHER_WIZARD_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Wizard),
        yours(),
        nontoken(),
    ])),
);

pub static CARD: CardDef = Printed::InallaArchmageRitualist
    .abilities(&[
        Ability::triggered(&ANOTHER_WIZARD_ENTERS)
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        create_copy(you(), Objects::TriggeredOn),
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::Indefinite,
                        ),
                        delay_with(2, those()),
                    ]),
                ),
            ]))
            .eminence(),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(5),
            },
        )]))
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 7)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INALLA: &str = Card::InallaArchmageRitualist;
    /// A 1/1 Wizard for {U}.
    const WIZARD: &str = Card::FugitiveWizard;
    /// A spell for {0}, so that its controller always has something to decide.
    const OTHER: &str = Prop::ColorlessCreature;
    const ISLAND: &str = Card::Island;
    const THEIRS: &str = Prop::Vanilla;
    const MURDER: &str = Card::Murder;

    /// A Commander game in P0's first main phase, with Inalla in P0's command zone.
    const COMMANDED: Scenario = Scenario::new("commanded")
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[WIZARD])
        .command_zone(P0, &[INALLA])
        .command_zone(P1, &[THEIRS])
        .hand(P0, &[WIZARD])
        .battlefield(P0, &[ISLAND, ISLAND]);

    pub const SCENARIOS: &[Scenario] = &[
        COMMANDED
            .titled("Inalla copies a Wizard from the command zone until the end step")
            .actions(&[
                ME.casts(WIZARD),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(WIZARD, 2),
                ME.attacks_with(WIZARD),
                advance_to(2, TurnStep::Upkeep),
                ME.controls(WIZARD, 1),
            ]),
        COMMANDED
            .titled("an opponent's Inalla in the command zone does nothing for your Wizard")
            .command_zone(P0, &[THEIRS])
            .command_zone(P1, &[INALLA])
            .actions(&[ME.casts(WIZARD), Resolve, stack(0), ME.controls(WIZARD, 1)]),
        COMMANDED
            .titled("you may decline to pay for Inalla's copy")
            .actions(&[
                ME.casts(WIZARD),
                Resolve,
                Resolve,
                ME.no(),
                ME.controls(WIZARD, 1),
                ME.tapped(ISLAND, 1),
            ]),
        // "If the commander is in an appropriate zone as the trigger event occurs but leaves that
        // zone, the ability won't do anything as it resolves."
        Scenario::new("Inalla's ability does nothing once Inalla has left the battlefield")
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[WIZARD, MURDER])
            .hand(P0, &[WIZARD, MURDER])
            .battlefield(
                P0,
                &[
                    INALLA,
                    ISLAND,
                    ISLAND,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(WIZARD),
                Resolve,
                stack(1),
                ME.casts(MURDER),
                ME.targets(INALLA),
                Resolve,
                Resolve,
                stack(0),
                ME.controls(INALLA, 0),
                ME.controls(WIZARD, 1),
            ]),
        // Three players: the player who isn't Inalla's controller loses the life.
        Scenario::new(
            "five Wizards, with Inalla among them, make one of two opponents lose 7 life",
        )
        .seats(3)
        .at(1, P0, TurnStep::PrecombatMain)
        .interaction(&[WIZARD])
        .battlefield(P0, &[INALLA, WIZARD, WIZARD, WIZARD, WIZARD])
        .hand(P0, &[OTHER])
        .life(P1, 20)
        .life(P2, 20)
        .actions(&[
            ME.activates(INALLA, 1),
            ME.targets_player(Player(P2)),
            ME.picks(WIZARD),
            ME.picks(WIZARD),
            ME.picks(WIZARD),
            ME.picks(WIZARD),
            Resolve,
            ME.tapped(WIZARD, 4),
            ME.tapped(INALLA, 1),
            Player(P2).life(13),
            THEM.life(20),
        ]),
    ];
}
