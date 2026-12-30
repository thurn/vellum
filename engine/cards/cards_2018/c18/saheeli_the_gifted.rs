// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli, the Gifted {2}{U}{R}
//! Legendary Planeswalker — Saheeli, loyalty 4
//!
//! +1: Create a 1/1 colorless Servo artifact creature token.
//! +1: The next spell you cast this turn has affinity for artifacts. (It costs {1} less to cast for
//! each artifact you control as you cast it.)
//! −7: For each artifact you control, create a token that's a copy of it. Those tokens gain haste.
//! Exile those tokens at the beginning of the next end step.
//! Saheeli, the Gifted can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SERVO: CardDef = Token::ServoToken.card();

/// "Each artifact you control."
const ARTIFACTS: Objects = permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]));

pub static CARD: CardDef = Printed::SaheeliTheGifted
    .abilities(&[
        Ability::loyalty(1).effect(&create_tokens(you(), &SERVO, 1)),
        Ability::loyalty(1).effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::NextAffinity(&Filter::Types(Types::ARTIFACT)),
            ),
            Duration::EndOfTurn,
        )),
        Ability::loyalty(-7).effect(&sequence(&[
            create_copy(you(), ARTIFACTS),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(3, those()),
        ])),
        Ability::triggered(&const { Trigger::step(TurnStep::End, Players::EachPlayer).next() })
            .effect(&exile(Objects::Carried)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&SERVO]);
