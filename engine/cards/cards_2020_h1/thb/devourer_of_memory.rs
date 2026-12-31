// Generated from the card store by `just card header`: notes go below the end marker.
//! Devourer of Memory {U}{B}
//! Creature — Nightmare, 2/1
//!
//! Whenever one or more cards are put into your graveyard from your library, this creature gets
//! +1/+1 until end of turn and can't be blocked this turn.
//! {1}{U}{B}: Mill a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevourerOfMemory
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Library),
                    },
                    vellum_card::Subject::A(Filter::Any),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
        Ability::activated(Cost::mana(mana("{1}{U}{B}"))).effect(&mill(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Devourer of Memory grows only once when Glimpse the Unthinkable mills three cards",
    )
    .interaction(&[Card::GlimpseTheUnthinkable])
    .seed(0)
    .at(1, P0, TurnStep::Untap)
    .battlefield(P0, &[Card::DevourerOfMemory, Card::Island, Card::Swamp])
    .hand(P0, &[Card::GlimpseTheUnthinkable])
    .library(P0, &[Card::Forest, Card::GrizzlyBears, Card::GrizzlyBears])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::GlimpseTheUnthinkable),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: None,
            count: 4,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::DevourerOfMemory,
            token: false,
            power: 3,
            toughness: 2,
        }),
    ])];
}
