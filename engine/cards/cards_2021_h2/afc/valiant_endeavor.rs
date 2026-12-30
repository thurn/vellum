// Generated from the card store by `just card header`: notes go below the end marker.
//! Valiant Endeavor {4}{W}{W}
//! Sorcery
//!
//! Roll two d6 and choose one result. Destroy each creature with power greater than or equal to
//! that result. Then create a number of 2/2 white Knight creature tokens with vigilance equal to
//! the other result.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Valiant Endeavor
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

static DESTROY_THEN_KNIGHTS: Effect = Effect::assign_pair(
    &destroy(permanents(Filter::All(&[
        creature(),
        Filter::stat(
            Stat::Power,
            Comparison::AtLeast,
            StatValue::Amount(&Amount::ThatMany),
        ),
    ]))),
    &create_tokens_arriving(you(), &KNIGHT, Amount::ThatMany, Arrival::NONE),
);

pub static CARD: CardDef = Printed::ValiantEndeavor
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: you(),
            count: Amount::Fixed(2),
            sides: 6,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then: &[DESTROY_THEN_KNIGHTS],
        }))),
    ])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KNIGHTS: &str = super::KNIGHT.name;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[Card::ValiantEndeavor])
        .battlefield(P0, &[Card::Plains; 6])
        .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature]);

    const CAST: Action = ME.casts(Card::ValiantEndeavor);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("creatures with the chosen power or more are destroyed, then Knights arrive")
            .rolls(&[3, 1])
            .actions(&[
                CAST,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                THEM.controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::GreenWhiteCreature, 0),
                ME.controls(KNIGHTS, 1),
            ]),
        SETUP
            .titled("Knights at the threshold survive because they arrive afterwards")
            .rolls(&[2, 4])
            .actions(&[
                CAST,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::GreenWhiteCreature, 0),
                ME.controls(KNIGHTS, 4),
            ]),
    ];
}
