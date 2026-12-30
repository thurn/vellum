//! Villainous choices, and modes at random that a condition lets the controller choose.

use crate::prelude::*;
use crate::render::render_ability;

/// Damocles Base, Sword of Kang.
#[test]
fn a_villainous_choice_calls_the_player_they_in_both_options() {
    static ABILITY: Ability =
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&villainous_choice(
            that_player(),
            &[
                sacrifice_chosen(that_player(), Filter::All(&[creature(), nontoken()]), 1),
                sequence(&[lose_life(that_player(), 2), draw(you(), 2)]),
            ],
        ));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever this permanent deals combat damage to a player, that player faces a villainous \
         choice — They sacrifice a nontoken creature of their choice, or they lose 2 life and you \
         draw two cards."
    );
}

/// Midnight Crusader Shuttle.
#[test]
fn an_option_that_takes_a_creature_names_it_once_and_then_has_it_attack() {
    static ABILITY: Ability = Ability::triggered(&Trigger::ATTACKS).effect(&villainous_choice(
        defending_player(),
        &[
            sacrifice_chosen(defending_player(), creature(), 1),
            sequence(&[
                choose(
                    you(),
                    permanents_controlled_by(&Players::DefendingPlayer, creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                modify(those(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Keyword(&KeywordEffect::AttackAfterControl {
                    creatures: those(),
                    player: defending_player(),
                }),
            ]),
        ],
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever this permanent attacks, defending player faces a villainous choice — That player \
         sacrifices a creature of their choice, or you gain control of a creature of your choice \
         that player controls until end of turn. If you gain control of a creature this way, tap \
         it, and it's attacking that player."
    );
}

/// The Beast, Deathless Prince.
#[test]
fn combat_damage_to_a_creatures_owner_says_its_owner() {
    static ABILITY: Ability =
        Ability::triggered(&Trigger::combat_damage_to_owner()).effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever a creature deals combat damage to its owner, draw a card."
    );
}

/// Typhoid Mary, Fractured.
#[test]
fn a_random_mode_says_when_its_controller_chooses_instead() {
    static YOU_CHOOSE: ExtraModes = ExtraModes::choose_instead(Condition::Compare(
        Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ));
    static ABILITY: Ability = Ability::triggered(&Trigger::ATTACKS).choosing(
        &Modal::choose_one_at_random(&[
            Mode::new(&draw(you(), 1), &[]).costed(ManaCost::NONE, Some("Mary")),
            Mode::new(&gain_life(you(), 2), &[]),
        ])
        .with_extra(&YOU_CHOOSE),
    );
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever this permanent attacks, choose one at random. If you discarded a card this \
         turn, you choose one instead.\n• Mary — Draw a card.\n• You gain 2 life."
    );
}
