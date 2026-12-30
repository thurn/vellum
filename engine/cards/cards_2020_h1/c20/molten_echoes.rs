// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Echoes {2}{R}{R}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Whenever a nontoken creature you control of the chosen type enters, create a token that's a copy
//! of that creature. That token gains haste. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A nontoken creature you control of the chosen type".
const CHOSEN_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        yours(),
        nontoken(),
        Filter::Chosen(ChosenKind::CreatureType),
    ])),
);

pub static CARD: CardDef = Printed::MoltenEchoes
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(&CHOSEN_ENTERS).effect(&sequence(&[
            create_copy(you(), Objects::TriggeredOn),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ECHOES: &str = Card::MoltenEchoes;
    const ELF: &str = Card::LlanowarElves;
    const BEAR: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Molten Echoes copies a creature of the chosen type until the end step")
                .interaction(&[ELF])
                .hand(P0, &[ECHOES, ELF, BEAR])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    ME.casts(ECHOES),
                    Resolve,
                    ME.chooses_named("Elf"),
                    ME.casts(BEAR),
                    Resolve,
                    stack(0),
                    ME.casts(ELF),
                    Resolve,
                    Resolve,
                    ME.controls(ELF, 2),
                    ME.passes(),
                    ME.attacks_with(ELF),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(ELF, 1),
                ]),
        ];
}
