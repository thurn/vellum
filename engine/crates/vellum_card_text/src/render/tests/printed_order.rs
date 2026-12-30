//! Phrases whose words follow the card's print: two creature types that name one kind, the
//! step a conditional return waits for, a check said after its instruction, a hand's card
//! asked a mana value, two fighting creatures, and a keyword line below an ability. Each
//! stands beside the nearest form that must not change.

use crate::characteristics::Keywords;
use crate::definition::{CardDef, Face, Wording, card};
use crate::filter::stat::mana_value_at_least;
use crate::phrases::blocked_by;
use crate::prelude::*;
use crate::render::tests::render_creature_rule;
use crate::render::{render, render_ability};

const SCIONS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Scion),
    Filter::Subtype(Subtype::Eldrazi),
]);

#[test]
fn creature_types_alone_name_who_cannot_block() {
    static BOTH: RuleChange = blocked_by(Objects::This, BlockedBy::Matching(&SCIONS));
    static FLIERS: RuleChange = blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::All(&[
            Filter::Subtype(Subtype::Scion),
            Filter::Keywords(Keywords::FLYING),
        ])),
    );
    assert_eq!(
        render_creature_rule(&BOTH),
        "This creature can't be blocked by Eldrazi Scions."
    );
    assert_eq!(
        render_creature_rule(&FLIERS),
        "This creature can't be blocked by Scion creatures with flying."
    );
}

#[test]
fn a_conditional_return_waits_for_each_end_step() {
    const EACH_END: Trigger = Trigger::step(TurnStep::End, Players::EachPlayer);
    static AHEAD: Condition = Condition::Compare(
        Amount::Life(Players::You),
        Comparison::MoreThan,
        Amount::StartingLife(Players::You),
    );
    static BACK: Effect = return_to_hand(this());
    static GONE: Effect = sacrifice(this());
    let lead = |ability: Ability| {
        let text = render_ability(&ability);
        text.split(", ").next().unwrap_or_default().to_owned()
    };
    assert_eq!(
        lead(Ability::triggered(&EACH_END).only_if(&AHEAD).effect(&BACK)),
        "At the beginning of each end step"
    );
    assert_eq!(
        lead(Ability::triggered(&EACH_END).effect(&BACK)),
        "At the beginning of the end step"
    );
    assert_eq!(
        lead(Ability::triggered(&EACH_END).only_if(&AHEAD).effect(&GONE)),
        "At the beginning of the end step"
    );
}

const fn control_if(comparison: Comparison, then: &'static Effect) -> Effect {
    if_then(
        Condition::Compare(
            Amount::Power(target()),
            comparison,
            Amount::Paid(PaidAmount::ColorsSpent),
        ),
        then,
    )
}

#[test]
fn control_checks_the_targets_power_after_the_instruction() {
    static CONTROL: Effect = modify(target(), &[Modification::Control], Duration::Indefinite);
    static AT_MOST: Effect = control_if(Comparison::AtMost, &CONTROL);
    static AT_LEAST: Effect = control_if(Comparison::AtLeast, &CONTROL);
    static TARGET: TargetSpec = TargetSpec::creature();
    let text = |effect| render_ability(&Ability::spell().target(&TARGET).effect(effect));
    let after = text(&AT_MOST);
    assert!(
        after.starts_with(
            "Gain control of target creature if its power is less than or equal to the number \
             of colors of mana spent to cast"
        ),
        "{after}"
    );
    let before = text(&AT_LEAST);
    assert!(before.starts_with("If target creature's power"), "{before}");
}

#[test]
fn a_hand_is_named_before_the_mana_value_of_its_card() {
    static THEM: Players = target_player();
    const fn taken(filter: Filter) -> Effect {
        choose(
            you(),
            cards_in(Zone::Hand, &THEM, filter),
            Prompt::new(Purpose::Choose).most(1),
        )
    }
    static THREE: Effect = sequence(&[
        reveal(hand_of(&target_player())),
        taken(mana_value_at_least(3)),
        exile(those()),
    ]);
    static CREATURE: Effect = sequence(&[
        reveal(hand_of(&target_player())),
        taken(Filter::Types(Types::CREATURE)),
        exile(those()),
    ]);
    static PLAYER: TargetSpec = TargetSpec::player();
    let text = |effect| render_ability(&Ability::spell().target(&PLAYER).effect(effect));
    assert_eq!(
        text(&THREE),
        "Target player reveals their hand. You choose a card from it with mana value 3 or \
         greater and exile that card."
    );
    assert_eq!(
        text(&CREATURE),
        "Target player reveals their hand. You choose a creature card from it and exile that \
         card."
    );
}

#[test]
fn of_two_fighting_creatures_the_doomed_one_is_described() {
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::one(TargetKind::Permanent, Filter::All(&[creature(), yours()])),
        TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        ),
    ];
    static FIGHT: Effect = sequence(&[
        fight(target(), nth_target(1)),
        exile_instead_if_dies_this_turn(nth_target(1)),
    ]);
    static ALONE: Effect = sequence(&[
        fight(this(), target()),
        exile_instead_if_dies_this_turn(target()),
    ]);
    static ONE: TargetSpec = TargetSpec::creature();
    let both = render_ability(&Ability::spell().targeting(&TARGETS).effect(&FIGHT));
    assert!(
        both.ends_with(
            "If the creature an opponent controls would die this turn, exile it instead."
        ),
        "{both}"
    );
    let one = render_ability(&Ability::spell().target(&ONE).effect(&ALONE));
    assert!(
        one.ends_with("If that creature would die this turn, exile it instead."),
        "{one}"
    );
}

const FACE: Face = Face {
    types: Types::CREATURE,
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::TRAMPLE,
    abilities: &[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&gain_life(you(), 2)),
    ],
    ..Face::EMPTY
};

#[test]
fn a_marked_ability_stands_above_the_keyword_line() {
    static PLAIN: CardDef = card("Test Herald", &[FACE]);
    static MARKED: CardDef = card(
        "Test Herald",
        &[FACE.wordings(&[Wording::of(0).before_keywords()])],
    );
    assert!(
        render(&PLAIN).starts_with("Trample\n"),
        "{}",
        render(&PLAIN)
    );
    let marked = render(&MARKED);
    let lines: Vec<&str> = marked.lines().collect();
    assert_eq!(lines.len(), 3, "{marked}");
    assert_eq!(lines[1], "Trample", "{marked}");
}

#[test]
fn only_the_graveyards_owner_exiles_from_it_in_one_verb() {
    static OPPONENT: TargetSpec = TargetSpec::opponent();
    static THEM: Players = target_player();
    const fn taken(chooser: Players) -> Effect {
        choose(
            chooser,
            cards_in(Zone::Graveyard, &THEM, Filter::Any),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Exile, Place::None),
        )
    }
    static THEIRS: Effect = sequence(&[taken(target_player()), exile(those())]);
    static MINE: Effect = sequence(&[taken(you()), exile(those())]);
    let text = |effect| render_ability(&Ability::spell().target(&OPPONENT).effect(effect));
    assert_eq!(
        text(&THEIRS),
        "Target opponent exiles a card from their graveyard."
    );
    assert!(text(&MINE).contains("hoose"), "{}", text(&MINE));
}
