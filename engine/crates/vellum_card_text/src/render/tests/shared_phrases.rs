//! Phrases that follow from the shape of an instruction, against the Oracle text of the cards
//! that share each one.

use super::{one_face, render};
use crate::effect::build::{
    cards_in, choose_cards_among, choose_name_among, discard_at_random, discard_cards, each_player,
    hand_of, may_repeat, nonland, nth_target, permanents, prevent_all_from_chosen_source,
    prevent_damage, return_to_battlefield, return_to_hand, reveal, target, target_player,
    that_player, those,
};
use crate::prelude::{
    Ability, Amount, CardDef, Colors, Condition, DamageMatch, Effect, Face, Filter, Objects,
    Players, PreventSide, Prevention, Recipients, Replacement, Rewrite, TargetSpec, Trigger,
    TurnStep, Types, Zone, discard, draw, if_then, mana, sacrifice, sacrifice_chosen, sequence,
    this, when_enters, you,
};
use crate::{ChosenKind, Replaced};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const EVERYTHING: Recipients = Recipients::Both(
    Players::EachPlayer,
    Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Any,
    },
);

#[test]
fn a_sacrifice_of_this_is_unless_the_mana_was_spent() {
    static CARD: CardDef = one_face(
        "Test Herald",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            when_enters(&if_then(
                Condition::Not(&Condition::SpentMana(mana("{U}"))),
                &sacrifice(this()),
            )),
            when_enters(&if_then(
                Condition::Not(&Condition::SpentMana(mana("{B}"))),
                &sacrifice(this()),
            )),
        ])],
    );
    assert_eq!(
        render(&CARD),
        "When this creature enters, sacrifice it unless {U} was spent to cast it.\n\
         When this creature enters, sacrifice it unless {B} was spent to cast it."
    );
}

#[test]
fn damage_one_object_deals_is_said_as_what_it_would_deal() {
    static OAF: CardDef = one_face(
        "Test Oaf",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::replacing(&Replacement {
                replaces: Replaced::Damage(&DamageMatch {
                    source: Filter::OneOf(&Objects::This),
                    to: Some(Recipients::Permanents(permanents(Filter::All(&[
                        CREATURE,
                        Filter::Colors(Colors::RED),
                    ])))),
                    combat: None,
                }),
                rewrite: Rewrite::PreventAll,
            })])],
    );
    static PLOY: CardDef = one_face(
        "Test Ploy",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()
                .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
                .effect(&sequence(&[
                    prevent_damage(
                        Recipients::Permanents(target()),
                        Prevention::All,
                        None,
                        PreventSide::By,
                        true,
                    ),
                    prevent_damage(
                        Recipients::Permanents(nth_target(1)),
                        Prevention::All,
                        None,
                        PreventSide::To,
                        true,
                    ),
                ]))])],
    );
    static SPIRES: CardDef = one_face(
        "Test Spires",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::spell().effect(&prevent_all_from_chosen_source(EVERYTHING))])],
    );
    assert_eq!(
        render(&OAF),
        "Prevent all damage that this creature would deal to red creatures."
    );
    assert_eq!(
        render(&PLOY),
        "Prevent all combat damage target creature would deal this turn. Prevent all combat \
         damage that would be dealt to target creature this turn."
    );
    assert_eq!(
        render(&SPIRES),
        "Prevent all damage a source of your choice would deal this turn."
    );
}

#[test]
fn cards_leaving_every_graveyard_are_returned_by_each_player() {
    static CATACOMBS: CardDef = one_face(
        "Test Catacombs",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&return_to_hand(cards_in(
                Zone::Graveyard,
                &each_player(),
                CREATURE,
            )))])],
    );
    static MARCH: CardDef = one_face(
        "Test March",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::EachPlayer, CREATURE)).effect(
                    &return_to_battlefield(cards_in(
                        Zone::Graveyard,
                        &each_player(),
                        Filter::SameNameAs(&Objects::TriggeredOn),
                    )),
                ),
            ])],
    );
    assert_eq!(
        render(&CATACOMBS),
        "Each player returns all creature cards from their graveyard to their hand."
    );
    assert_eq!(
        render(&MARCH),
        "Whenever a player casts a creature spell, each player returns all cards with the same \
         name as that spell from their graveyard to the battlefield."
    );
}

#[test]
fn what_another_player_or_chance_took_is_that_card_or_creature() {
    static RATS: CardDef = one_face(
        "Test Rats",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::player())
                .effect(&sequence(&[
                    discard(target_player(), 1),
                    Effect::DealDamage {
                        to: Recipients::Players(target_player()),
                        amount: Amount::ManaValue(those()),
                    },
                ]))])],
    );
    const PROCESS: Effect = sequence(&[
        discard_at_random(you(), Amount::Fixed(1)),
        if_then(
            Condition::Did,
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(CREATURE)),
                amount: Amount::ManaValue(those()),
            },
        ),
    ]);
    static CARNAGE: CardDef = one_face(
        "Test Carnage",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&may_repeat(you(), &PROCESS))])],
    );
    static JUSTICE: CardDef = one_face(
        "Test Justice",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::player())
                .effect(&sequence(&[
                    sacrifice_chosen(target_player(), CREATURE, 1),
                    Effect::Draw {
                        player: you(),
                        count: Amount::Power(Objects::Sacrificed),
                    },
                ]))])],
    );
    assert!(render(&RATS).contains("equal to that card's mana value"));
    assert!(render(&CARNAGE).contains("equal to that card's mana value"));
    assert!(render(&JUSTICE).contains("that creature's power"));
}

#[test]
fn a_player_who_had_to_and_did_not_could_not() {
    static DEMON: CardDef = one_face(
        "Test Demon",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::EachPlayer,
            ))
            .effect(&sequence(&[
                sacrifice_chosen(that_player(), CREATURE, 1),
                if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
            ]))])],
    );
    const NONLAND: Filter = nonland();
    static PRY: CardDef = one_face(
        "Test Pry",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::player())
                .effect(&sequence(&[
                    choose_name_among(you(), &NONLAND),
                    reveal(hand_of(&target_player())),
                    choose_cards_among(
                        target_player(),
                        cards_in(
                            Zone::Hand,
                            &target_player(),
                            Filter::Chosen(ChosenKind::CardName),
                        ),
                        1,
                    ),
                    discard_cards(those()),
                    if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
                ]))])],
    );
    assert_eq!(
        render(&DEMON),
        "At the beginning of each player's upkeep, that player sacrifices a creature of their \
         choice. If the player can't, sacrifice this creature."
    );
    assert_eq!(
        render(&PRY),
        "Choose a nonland card name. Target player reveals their hand. That player discards a \
         card with that name. If they can't, you draw a card."
    );
}

#[test]
fn entering_and_leaving_grants_are_one_sentence_only_with_one_effect() {
    static DRAW: Effect = draw(you(), 1);
    static TWO: Effect = draw(you(), 2);
    static COMMANDERS: LayerSpec = LayerSpec {
        affected: permanents(crate::Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::grant(0), Modification::grant(1)],
    };
    static SAME: CardDef = one_face(
        "Test Sage",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::static_ability(&COMMANDERS)])
            .grants(&[
                when_enters(&DRAW),
                Ability::triggered(&Trigger::LEAVES)
                    .effect(&DRAW)
                    .in_paragraph_before(),
            ])],
    );
    static OTHER: CardDef = one_face(
        "Test Scholar",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::static_ability(&COMMANDERS)])
            .grants(&[
                when_enters(&DRAW),
                Ability::triggered(&Trigger::LEAVES)
                    .effect(&TWO)
                    .in_paragraph_before(),
            ])],
    );
    assert_eq!(
        render(&SAME),
        "Creatures have \"When this creature enters or leaves the battlefield, draw a card.\""
    );
    assert!(!render(&OTHER).contains("enters or leaves"));
}
