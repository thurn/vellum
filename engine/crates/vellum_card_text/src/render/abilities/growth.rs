//! The keyword lines of evolve, increment, mentor and renown (`crate::ability::keywords::growth`),
//! with Oracle's reminder text.

use super::Ability;
use crate::render::words::counted;

/// The keyword line of a growth keyword's ability, "Evolve (Whenever a creature you control
/// enters, ...)", or `None` for any other ability.
pub(super) fn growth_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    let (keyword, text) = if ability.is_evolve() {
        (
            "Evolve".to_owned(),
            "Whenever a creature you control enters, if that creature has greater power or \
             toughness than this creature, put a +1/+1 counter on this creature."
                .to_owned(),
        )
    } else if ability.is_increment() {
        (
            "Increment".to_owned(),
            "Whenever you cast a spell, if the amount of mana you spent is greater than this \
             creature's power or toughness, put a +1/+1 counter on this creature."
                .to_owned(),
        )
    } else if ability.is_mentor() {
        (
            "Mentor".to_owned(),
            "Whenever this creature attacks, put a +1/+1 counter on target attacking creature \
             with lesser power."
                .to_owned(),
        )
    } else {
        let n = ability.renown_count()?;
        let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
        (
            format!("Renown {n}"),
            format!(
                "When this creature deals combat damage to a player, if it isn't renowned, put \
                 {counters} on it and it becomes renowned."
            ),
        )
    };
    Some(if reminder {
        format!("{keyword} ({text})")
    } else {
        keyword
    })
}

#[cfg(test)]
mod tests {
    use super::growth_keyword;
    use crate::effect::build::{add_counters, creature, this};
    use crate::{
        Ability, Amount, Comparison, Condition, CounterKind, Filter, Objects, PaidAmount, Players,
        Trigger,
    };

    #[test]
    fn increment_renders_keyword_and_literal_trigger_does_not() {
        static LITERAL_TRIGGER: Trigger = Trigger::casts(Players::You, Filter::Any);
        static LITERAL_CONDITION: Condition = Condition::All(&[
            Condition::Is(this(), creature()),
            Condition::Any(&[
                Condition::Compare(
                    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    Comparison::MoreThan,
                    Amount::Power(this()),
                ),
                Condition::Compare(
                    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                    Comparison::MoreThan,
                    Amount::Toughness(this()),
                ),
            ]),
        ]);
        static LITERAL_EFFECT: crate::Effect = add_counters(this(), CounterKind::PlusOne, 1);

        let increment = Ability::increment();
        assert_eq!(
            growth_keyword(&increment, true).as_deref(),
            Some(
                "Increment (Whenever you cast a spell, if the amount of mana you spent is \
                 greater than this creature's power or toughness, put a +1/+1 counter on this \
                 creature.)"
            )
        );
        assert_eq!(
            growth_keyword(&increment, false).as_deref(),
            Some("Increment")
        );

        // Control: a literal trigger with the same shape must not fold into the keyword line.
        let literal = Ability::triggered(&LITERAL_TRIGGER)
            .only_if(&LITERAL_CONDITION)
            .effect(&LITERAL_EFFECT);
        assert_eq!(growth_keyword(&literal, true), None);
        assert_eq!(growth_keyword(&literal, false), None);

        // Mutating the static-backed ability must not fold into the keyword line either.
        let modified = increment.in_paragraph_before();
        assert_eq!(growth_keyword(&modified, true), None);
    }
}
