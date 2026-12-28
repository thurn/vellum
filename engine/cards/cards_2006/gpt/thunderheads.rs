// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderheads {2}{U}
//! Instant
//!
//! Replicate {2}{U} (When you cast this spell, copy it for each time you paid its replicate cost.)
//! Create a 3/3 blue Weird creature token with defender and flying. Exile it at the beginning of
//! the next end step.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static WEIRD: CardDef = unprinted_token(
    "Weird Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Weird]),
    Colors::BLUE,
    Some((3, 3)),
)
.keywords(Keywords::DEFENDER.union(Keywords::FLYING))
.card();

pub static CARD: CardDef = Printed::Thunderheads
    .casting(&[CastingOption::Replicate {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &WEIRD, 1),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&WEIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Each replicated Thunderheads exiles its own Weird at the end step")
                .hand(P0, &[Card::Thunderheads])
                .battlefield(P0, &[Card::Island; 6])
                .at(3, P0, TurnStep::PrecombatMain)
                .actions(&[
                    ME.casts(Card::Thunderheads),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    Resolve,
                    Resolve,
                    Resolve,
                    ME.controls("Weird Token", 2),
                    advance_to(3, TurnStep::PostcombatMain),
                    ME.passes(),
                    ME.chooses(DecisionKind::TriggerOrder, "Weird Token"),
                    advance_to(4, TurnStep::Upkeep),
                    ME.controls("Weird Token", 0),
                ]),
        ];
}
