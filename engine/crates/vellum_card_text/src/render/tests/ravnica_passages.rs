//! Passages of several instructions, targets or abilities that their shape alone words.

use crate::prelude::*;
use crate::render::{render, render_ability};
use crate::{SpecIx, Subject};

const NO_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::Equal,
    Amount::Fixed(0),
);

#[test]
fn a_chosen_type_sorts_the_revealed_cards_between_hand_and_graveyard() {
    const THEM: Objects = Objects::RevealedBy(&Players::You);
    const CHOSEN: Filter = Filter::Chosen(ChosenKind::CardType);
    static SPELL: Ability = Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CardType),
        reveal(top_of_library(&Players::You, 4)),
        return_to_hand(matching(&THEM, CHOSEN)),
        Effect::PutIntoGraveyard(matching(&THEM, Filter::Not(&CHOSEN))),
    ]));
    assert_eq!(
        render_ability(&SPELL),
        "Choose a card type, then reveal the top four cards of your library. Put all cards of \
         the chosen type revealed this way into your hand and the rest into your graveyard."
    );
}

#[test]
fn a_target_in_a_graveyard_and_one_on_the_battlefield_each_say_where_they_are() {
    static SPELL: Ability = Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::CREATURE)),
            TargetSpec::creature(),
        ])
        .effect(&return_to_hand(Objects::And(&target(), &nth_target(1))));
    assert_eq!(
        render_ability(&SPELL),
        "Return target creature card from a graveyard and target creature on the battlefield \
         to their owners' hands."
    );
}

#[test]
fn cards_revealed_at_random_are_discarded_in_one_sentence() {
    static SPELL: Ability = Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_random_up_to(hand_of(&target_player()), Amount::Fixed(2)),
            reveal(those()),
            discard_cards(matching(&Objects::Those, nonland())),
        ]));
    assert_eq!(
        render_ability(&SPELL),
        "Target player reveals two cards at random from their hand, then discards each nonland \
         card revealed this way."
    );
}

#[test]
fn each_of_two_players_discards_a_card_of_the_others_choice() {
    static ABILITY: Ability = Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&Players::You)),
            choose(
                target_player(),
                cards_in(Zone::Hand, &Players::You, Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]));
    assert_eq!(
        render_ability(&ABILITY),
        "{T}: Reveal your hand and discard a card of target opponent's choice. Then that player \
         reveals their hand and discards a card of your choice."
    );
}

#[test]
fn an_alternative_that_destroys_the_damaged_targets_follows_its_flavor_word() {
    static CARD: CardDef = card(
        "Sample",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::exactly(
                    2,
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&if_else(
                    NO_CARDS,
                    &destroy(target()),
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                ))])
            .flavor_words(&[FlavorWord::instead_last(0, "Hellbent")])],
    );
    assert_eq!(
        render(&CARD),
        "Sample deals 2 damage to each of two target creatures.\nHellbent — Destroy those \
         creatures instead if you have no cards in hand."
    );
}

#[test]
fn damage_a_rider_makes_unpreventable_is_said_once() {
    static CARD: CardDef = card(
        "Sample",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[
                Ability::spell()
                    .target(&TargetSpec::any_target())
                    .effect(&sequence(&[
                        if_else(
                            NO_CARDS,
                            &Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                                to: Recipients::target(SpecIx::new(0)),
                                amount: Amount::X,
                            }),
                            &Effect::DealDamage {
                                to: Recipients::target(SpecIx::new(0)),
                                amount: Amount::X,
                            },
                        ),
                        exile_instead_if_dies_this_turn(Objects::Matching(
                            &Objects::Those,
                            creature(),
                        )),
                    ])),
                Ability::rule_change(&RuleChange {
                    players: Players::EachPlayer,
                    what: Governed::Counter(Objects::This),
                    when: When::Never,
                })
                .only_if(&NO_CARDS),
            ])
            .flavor_words(&[FlavorWord::new(1, "Hellbent")])],
    );
    assert_eq!(
        render(&CARD),
        "Sample deals X damage to any target. If a creature dealt damage this way would die \
         this turn, exile it instead.\nHellbent — If you have no cards in hand, this spell \
         can't be countered and the damage can't be prevented."
    );
}

#[test]
fn an_ability_that_waits_on_a_player_other_than_the_owner_names_that_player() {
    const STOLEN: Condition = Condition::Is(Objects::This, Filter::Not(&Filter::OwnedByController));
    static ABILITY: Ability = Ability::triggered(&Trigger::state(&STOLEN)).effect(&sequence(&[
        sacrifice(this()),
        if_then(Condition::Did, &deal_damage_to(you(), 7)),
    ]));
    assert_eq!(
        render_ability(&ABILITY),
        "When a player other than this permanent's owner controls it, that player sacrifices \
         it. If the player does, this permanent deals 7 damage to the player."
    );
}

#[test]
fn damage_to_a_player_from_any_source_names_the_player() {
    static ABILITY: Ability = Ability::triggered(
        &const {
            Trigger::deals_at_least_to_player(Subject::A(Filter::Any), 3)
                .whose(Players::EachOpponent)
        },
    )
    .effect(&discard(that_player(), 1));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever an opponent is dealt 3 or more damage by a single source, that player \
         discards a card."
    );
}

#[test]
fn the_active_player_of_a_combat_damage_trigger_is_the_attacking_player() {
    static ABILITY: Ability = Ability::triggered(&Trigger::is_dealt_damage(Subject::This, true))
        .effect(&sequence(&[
            Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
            Effect::LoseLife {
                player: Players::Who(&Players::EachPlayer, &Condition::TurnOf(Players::You)),
                amount: Amount::Carried,
            },
        ]));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever this permanent is dealt combat damage, you gain that much life and attacking \
         player loses that much life."
    );
}

#[test]
fn creatures_without_a_keyword_are_named_first_for_a_turn() {
    static ABILITY: Ability = Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&change_rule(
        &blocked_by(
            this(),
            BlockedBy::Matching(&Filter::Not(&Filter::Keywords(Keywords::DEFENDER))),
        ),
        Duration::EndOfTurn,
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "{1}{R}: Creatures without defender can't block this permanent this turn."
    );
}
