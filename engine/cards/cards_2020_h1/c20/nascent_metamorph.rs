// Generated from the card store by `just card header`: notes go below the end marker.
//! Nascent Metamorph {1}{U}
//! Creature — Shapeshifter, 1/1
//!
//! Whenever this creature attacks or blocks, target opponent reveals cards from the top of their
//! library until they reveal a creature card. This creature becomes a copy of that card until end
//! of turn. Then that player puts all cards revealed this way on the bottom of their library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&target_player());

static COPY_THE_CREATURE: Effect = sequence(&[
    reveal_until(target_player(), creature()),
    if_then(
        Condition::Is(last_of_those(), creature()),
        &Effect::BecomeCopy {
            objects: this(),
            of: last_of_those(),
            except: None,
            duration: Duration::EndOfTurn,
        },
    ),
    put_into_library(REVEALED, LibraryPosition::BottomRandom),
]);

pub static CARD: CardDef = Printed::NascentMetamorph
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::opponent())
            .effect(&COPY_THE_CREATURE),
        Ability::triggered(&Trigger::BLOCKS)
            .target(&TargetSpec::opponent())
            .effect(&COPY_THE_CREATURE)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const METAMORPH: &str = Card::NascentMetamorph;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("attacking, it becomes a copy of the creature the opponent reveals")
                .battlefield(P0, &[METAMORPH])
                .library(P1, &[Card::Island, Card::GrizzlyBears, Card::Island])
                .actions(&[
                    ME.attacks_with(METAMORPH),
                    Resolve,
                    ME.pt(Card::GrizzlyBears, 2, 2),
                ]),
        ];
}
