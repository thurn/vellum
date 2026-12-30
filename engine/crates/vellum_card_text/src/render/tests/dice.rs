//! A die roll and its results table, and a flavor word, against Oracle text.

use super::{one_face, render, render_ability};
use crate::prelude::{
    Ability, Amount, CardDef, CastFace, CastTerms, ChoiceEffect, Cost, Effect, Face, Filter,
    FlavorWord, LibraryOrder, Objects, Players, Trigger, Types, Zone, cards_in, dig, draw, mana,
    may_cast_up_to_free, row, row_up, sequence, taken_into_hand, you,
};

/// Arcane Investigator: the flavor word, the roll, and a row a line, with the em dash and bar
/// the card store prints.
#[test]
fn a_table_renders_a_row_to_a_line_after_its_flavor_word() {
    static INVESTIGATOR: CardDef = one_face(
        "Test Investigator",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[
                Ability::activated(Cost::mana(mana("{5}{U}"))).effect(&Effect::roll_d(
                    20,
                    &[
                        row(1, 9, &[draw(you(), 1)]),
                        row(
                            10,
                            20,
                            &[dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)],
                        ),
                    ],
                )),
            ])
            .flavor_words(&[FlavorWord::new(0, "Search the Room")])],
    );
    assert_eq!(
        render(&INVESTIGATOR),
        "Search the Room — {5}{U}: Roll a d20.\n1—9 | Draw a card.\n10—20 | Look at the top \
         three cards of your library. Put one of them into your hand and the rest on the bottom \
         of your library in any order."
    );
}

/// A row with one result and a row with no upper end, "N+".
#[test]
fn a_single_result_and_an_open_row_render_as_printed() {
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::roll_d(
                6,
                &[
                    row(1, 1, &[draw(you(), 1)]),
                    row(2, 5, &[draw(you(), 2)]),
                    row_up(6, &[draw(you(), 3)]),
                ],
            ))])],
    );
    assert_eq!(
        render(&ROLLER),
        "{0}: Roll a d6.\n1 | Draw a card.\n2—5 | Draw two cards.\n6+ | Draw three cards."
    );
}

/// A roll with no results table renders as the one sentence "Roll a d20.", and the instruction
/// after it, which reads the result as its amount, follows as its own sentence.
#[test]
fn a_roll_without_a_table_is_one_sentence() {
    static AMOUNT: Effect = sequence(&[
        Effect::roll_d(20, &[]),
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]);
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&AMOUNT)])],
    );
    assert!(
        render(&ROLLER).starts_with("{0}: Roll a d20. "),
        "{}",
        render(&ROLLER)
    );
}

/// Dice rolled as one group: how many, which are ignored, what is added, and what follows.
#[test]
fn a_group_says_its_dice_its_bonus_and_what_follows() {
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
                ChoiceEffect::RollGroup(crate::effect::GroupRoll {
                    players: Players::You,
                    count: Amount::Fixed(2),
                    sides: 20,
                    bonus: Amount::Fixed(3),
                    highest_only: true,
                    then: &[draw(you(), 1)],
                }),
            ))])],
    );
    assert_eq!(
        render(&ROLLER),
        "{0}: Roll two d20 and ignore the lower roll and add 3. Draw a card."
    );
}

/// Two results are "that result" and "the other result" in what reads each.
#[test]
fn a_pair_names_the_result_each_instruction_reads() {
    static PAIR: Effect = Effect::assign_pair(
        &Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
        &Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
    );
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
                ChoiceEffect::RollGroup(crate::effect::GroupRoll {
                    players: Players::You,
                    count: Amount::Fixed(2),
                    sides: 12,
                    bonus: Amount::Fixed(0),
                    highest_only: false,
                    then: &[PAIR],
                }),
            ))])],
    );
    assert_eq!(
        render(&ROLLER),
        "{0}: Roll two d12 and choose one result. You gain life equal to that result. Then draw \
         cards equal to the other result."
    );
}

/// The table of a group follows the roll a row to a line, and one whose rows differ only in how many
/// spells they let a player cast says so once.
#[test]
fn a_groups_table_renders_as_printed() {
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::roll_d_plus(
                20,
                Amount::Fixed(3),
                &[Effect::result_table(&[
                    row(1, 14, &[draw(you(), 1)]),
                    row_up(15, &[draw(you(), 2)]),
                ])],
            )),
            Ability::activated(Cost::NONE).effect(&Effect::roll_d_plus(
                20,
                Amount::Fixed(0),
                &[
                    draw(you(), 1),
                    Effect::result_table(&[
                        row(
                            1,
                            19,
                            &[may_cast_up_to_free(you(), Objects::ExiledThisWay, 1)],
                        ),
                        row(
                            20,
                            20,
                            &[may_cast_up_to_free(you(), Objects::ExiledThisWay, 3)],
                        ),
                    ]),
                ],
            )),
        ])],
    );
    assert_eq!(
        render(&ROLLER),
        "{0}: Roll a d20 and add 3.\n1—14 | Draw a card.\n15+ | Draw two cards.\n{0}: Roll a d20. \
         Draw a card. You may cast up to X spells from among cards exiled this way without paying \
         their mana costs.\n1—19 | X is one.\n20 | X is three."
    );
}

/// A spell offered within a die result has the limit before the zone it is cast from.
#[test]
fn a_pair_limits_the_mana_value_of_a_spell_offered() {
    static TERMS: CastTerms = CastTerms::FREE.spells(&Filter::Types(Types::INSTANT));
    static PAIR: Effect = Effect::assign_pair(
        &Effect::Draw {
            player: you(),
            count: Amount::ThatMany,
        },
        &Effect::MayCast {
            player: you(),
            card: cards_in(Zone::Hand, &Players::You, Filter::Any),
            terms: &TERMS,
            free_below: Some(Amount::Plus(1, &Amount::ThatMany)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        },
    );
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&Effect::Choice(
                ChoiceEffect::RollGroup(crate::effect::GroupRoll {
                    players: Players::You,
                    count: Amount::Fixed(2),
                    sides: 8,
                    bonus: Amount::Fixed(0),
                    highest_only: false,
                    then: &[PAIR],
                }),
            ))])],
    );
    assert_eq!(
        render(&ROLLER),
        "{0}: Roll two d8 and choose one result. Draw cards equal to that result. Then you may \
         cast an instant spell with mana value less than or equal to the other result from your \
         hand without paying its mana cost."
    );
}

#[test]
fn dice_of_a_cost_and_of_an_entry_render_as_printed() {
    static ROLLER: CardDef = one_face(
        "Test Roller",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            Ability::replacing(&crate::Replacement::enters_with_rolled_counters(
                &Amount::X,
                6,
            )),
            Ability::activated(Cost::of(mana("{6}"), &[crate::CostPart::RollDie(8)]))
                .effect(&Effect::Monstrosity(Amount::X)),
        ])],
    );
    assert_eq!(
        render(&ROLLER),
        "As this creature enters, roll X d6. It enters with a number of +1/+1 counters on it \
         equal to the total of those results.\n{6}, Roll a d8: Monstrosity X, where X is the \
         result."
    );
}

/// The trigger names the die's face, not a result.
#[test]
fn a_trigger_on_a_dies_highest_face_says_so() {
    static WATCHER: Ability =
        Ability::triggered(&Trigger::natural_maximum(Players::You)).effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&WATCHER),
        "Whenever you roll a die's highest natural result, draw a card."
    );
}
