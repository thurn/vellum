// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Mirror {2}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if there are no Reflection tokens on the battlefield, create a
//! 2/2 white Reflection creature token.
//! {0}: Destroy target Reflection.
// End of the generated card header.
// Provisional (unread 47ba54c7b454, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static REFLECTION: CardDef = unprinted_token(
    "Reflection Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Reflection]),
    Colors::WHITE,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::SpiritMirror
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Reflection),
                    Filter::Token,
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&create_tokens(you(), &REFLECTION, 1)),
        Ability::activated(Cost::mana(ManaCost::NONE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Reflection),
            ))
            .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&REFLECTION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Spirit Mirror destroys Chameleon Colossus as a Reflection")
                .interaction(&[Card::ChameleonColossus])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::ChameleonColossus])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::SpiritMirror])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::activate(P1, Card::SpiritMirror, 1),
                    Action::choose(P1, DecisionKind::Target, Card::ChameleonColossus),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::ChameleonColossus,
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::ChameleonColossus),
                        count: 1,
                    }),
                ]),
        ];
}
