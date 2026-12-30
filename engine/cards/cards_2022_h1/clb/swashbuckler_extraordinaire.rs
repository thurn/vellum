// Generated from the card store by `just card header`: notes go below the end marker.
//! Swashbuckler Extraordinaire {2}{R}
//! Creature — Dragon Rogue Warrior, 2/2
//!
//! When this creature enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Whenever you attack, you may sacrifice one or more Treasures. When you do, up to that many
//! target creatures gain double strike until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const YOUR_TREASURES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Treasure),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::SwashbucklerExtraordinaire
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&const { Trigger::attack(Players::You) }).effect(&sequence(&[
            choose_any_number(you(), YOUR_TREASURES, Prompt::new(Purpose::Sacrifice)),
            sacrifice(those()),
            reflexive_carrying(
                Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(1)),
                2,
                &Amount::ThatMany,
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWASHBUCKLER: &str = Card::SwashbucklerExtraordinaire;
    const TREASURE_TOKEN: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sacrificing one of two Treasures gives double strike to one creature")
                .battlefield(P0, &[SWASHBUCKLER])
                .permanents(
                    P0,
                    &[
                        Permanent::token(TREASURE_TOKEN),
                        Permanent::token(TREASURE_TOKEN),
                    ],
                )
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(SWASHBUCKLER),
                    Resolve,
                    ME.picks_up_to(TREASURE_TOKEN),
                    ME.done_picking(),
                    ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    Resolve,
                    ME.controls(TREASURE_TOKEN, 1),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                ]),
        ];
}
