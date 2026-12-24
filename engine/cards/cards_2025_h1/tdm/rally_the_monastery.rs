// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Monastery {3}{W}
//! Instant
//!
//! This spell costs {2} less to cast if you've cast another spell this turn.
//! Choose one —
//! • Create two 1/1 white Monk creature tokens with prowess.
//! • Up to two target creatures you control each get +2/+2 until end of turn.
//! • Destroy target creature with power 4 or greater.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've cast another spell this turn": this one isn't counted yet when its cost is set.
const ANOTHER_SPELL: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &MONK, 2), &[]),
    Mode::new(
        &modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ),
        &[TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        )],
    ),
    Mode::new(
        &destroy(target()),
        &[TargetSpec::permanent(Filter::All(&[
            creature(),
            power_at_least(4),
        ]))],
    ),
]);

pub static CARD: CardDef = Printed::RallyTheMonastery
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&ANOTHER_SPELL),
        Ability::modal(&MODAL),
    ])
    .card()
    .creating(&[&MONK]);
