// Generated from the card store by `just card header`: notes go below the end marker.
//! Scurry of Gremlins {2}{R}{W}
//! Enchantment
//!
//! When this enchantment enters, create two 1/1 red Gremlin creature tokens. Then you get an amount
//! of {E} (energy counters) equal to the number of creatures you control.
//! Pay {E}{E}{E}{E}: Creatures you control get +1/+0 and gain haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Scurry of Gremlins
static GREMLIN: CardDef = Token::GremlinToken.card();

pub static CARD: CardDef = Printed::ScurryOfGremlins
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &GREMLIN, 2),
            Effect::AddPlayerCounters {
                player: Players::You,
                kind: CounterKind::Energy,
                count: Amount::Count(&permanents(creature_you_control())),
            },
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            4,
        )]))
        .effect(&modify(
            permanents(creature_you_control()),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&GREMLIN]);
