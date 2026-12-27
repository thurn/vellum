//! Wordings of temporary effects, counts and defending players, against the Oracle text of
//! Glacial Crasher, Polymorphist's Jest, Siege Dragon and Chasm Skulker.

use crate::definition::{CardDef, Face, card};
use crate::effect::Effect;
use crate::effect::build::{create_tokens_arriving, modify, permanents, permanents_controlled_by};
use crate::render::render_ability;
use crate::{
    Ability, Amount, Arrival, Comparison, Condition, CounterKind, Duration, Filter, Governed,
    Modification, Objects, Players, RuleChange, SpecIx, Subtype, TargetSpec, Trigger, Types, When,
};

#[test]
fn a_permanent_anywhere_is_said_with_there_is() {
    static CRASHER: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack(Objects::This),
        when: When::Never,
    })
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&permanents(Filter::Subtype(Subtype::Mountain))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )));
    assert_eq!(
        render_ability(&CRASHER),
        "This permanent can't attack unless there is a Mountain on the battlefield."
    );
}

#[test]
fn a_target_players_creatures_become_one_at_a_time() {
    static PLAYER: TargetSpec = TargetSpec::player();
    static FROGS: Effect = modify(
        permanents_controlled_by(
            &Players::Target(SpecIx::new(0)),
            Filter::Types(Types::CREATURE),
        ),
        &[
            Modification::LoseAllAbilities,
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::SetSubtype(Subtype::Frog),
        ],
        Duration::EndOfTurn,
    );
    let ability = Ability::spell().target(&PLAYER).effect(&FROGS);
    assert_eq!(
        render_ability(&ability),
        "Each creature target player controls loses all abilities and becomes a Frog with base \
         power and toughness 1/1 until end of turn."
    );
}

static TOKEN: CardDef = card(
    "Squid Token",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

#[test]
fn a_counter_count_of_tokens_is_x_where_the_ability_says_so() {
    static CREATE: Effect = create_tokens_arriving(
        Players::You,
        &TOKEN,
        Amount::Counters(Objects::This, CounterKind::PlusOne),
        Arrival::NONE,
    );
    let ability = Ability::triggered(&Trigger::DIES).where_x().effect(&CREATE);
    let text = render_ability(&ability);
    assert!(text.contains("create X 1/1"), "{text}");
    assert!(
        text.contains("where X is the number of +1/+1 counters"),
        "{text}"
    );
}
