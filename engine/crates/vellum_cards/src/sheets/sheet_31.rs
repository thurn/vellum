//! Sticker sheet 31, "Wrinkly Monkey Shenanigans".
//!
//! {TK}{TK} — {1}: Target creature can't block this creature this turn.
//! {TK}{TK}{TK}{TK} — Morbid — At the beginning of each end step, if a creature died this turn
//! and this permanent is a creature, put a -1/-1 counter on this permanent and draw a card.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &blocked_by(this(), BlockedBy::Matching(&Filter::OneOf(&target()))),
            Duration::EndOfTurn,
        ))],
    &[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::All(&[
                Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Is(this(), Filter::Types(Types::CREATURE)),
            ]))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::MinusOne, 1),
                draw(you(), 1),
            ])),
    ],
);
