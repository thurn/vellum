use crate::SpecIx;
use crate::effect::{Amount, Found};
use crate::ids::Zone;
use crate::phrases::instant_or_sorcery;
use crate::prelude::{
    Ability, Cost, CostPart, Effect, Filter, ManaCost, Objects, Players, TargetSpec, gain_life, you,
};
use crate::render::{render_ability, render_worded};
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{Reference, Wording};

static GAIN: Effect = gain_life(you(), 1);

/// Narcomoeba's "When this card is put into your graveyard from your library", and Emrakul,
/// the Aeons Torn's "is put into a graveyard from anywhere", each said by an ability that
/// works from a graveyard.
#[test]
fn a_card_put_into_a_graveyard_renders_with_whose_graveyard_and_where_from() {
    static LIBRARY: Trigger = Trigger::put_into_graveyard(Players::You, Some(Zone::Library));
    static ANYWHERE: Trigger = Trigger::put_into_graveyard(Players::EachPlayer, None);
    assert_eq!(
        render_ability(&Ability::triggered(&LIBRARY).in_graveyard().effect(&GAIN)),
        "When this card is put into your graveyard from your library, you gain 1 life."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&ANYWHERE).in_graveyard().effect(&GAIN)),
        "When this card is put into a graveyard from anywhere, you gain 1 life."
    );
}

/// Planar Void's "Whenever another card is put into a graveyard from anywhere".
#[test]
fn another_card_put_into_a_graveyard_renders_as_its_oracle_trigger() {
    static ANOTHER: Trigger = Trigger::of(
        TriggerEvent::PutIntoGraveyard { from: None },
        Subject::Another(Filter::Any),
    );
    assert_eq!(
        render_ability(&Ability::triggered(&ANOTHER).effect(&GAIN)),
        "Whenever another card is put into a graveyard from anywhere, you gain 1 life."
    );
}

/// Murktide Regent's "Whenever an instant or sorcery card leaves your graveyard".
#[test]
fn a_card_leaving_a_graveyard_renders_as_its_oracle_trigger() {
    static LEAVES: Trigger = Trigger::leaves_graveyard(Players::You, instant_or_sorcery());
    assert_eq!(
        render_ability(&Ability::triggered(&LEAVES).effect(&GAIN)),
        "Whenever an instant or sorcery card leaves your graveyard, you gain 1 life."
    );
}

/// Attuned Hunter's "Whenever one or more cards leave your graveyard during your turn".
#[test]
fn several_cards_leaving_a_graveyard_render_as_their_oracle_trigger() {
    static LEAVE: Trigger = Trigger::leaves_graveyard(Players::You, Filter::Any).batched();
    assert_eq!(
        render_ability(
            &Ability::triggered(&LEAVE)
                .triggers_while(&crate::effect::Condition::TurnOf(Players::You))
                .effect(&GAIN)
        ),
        "Whenever one or more cards leave your graveyard during your turn, you gain 1 life."
    );
}

/// Six's "During your turn, nonland permanent cards in your graveyard have retrace."
#[test]
fn granted_retrace_during_your_turn_renders_as_its_oracle_sentence() {
    use crate::characteristics::Types;
    use crate::continuous::{LayerSpec, Modification};
    use crate::effect::build::nonland;
    use crate::effect::{Condition, Objects};

    static GRANT: LayerSpec = LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Graveyard),
            Filter::Types(Types::PERMANENT),
            nonland(),
        ])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::GrantRetrace],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&GRANT)),
        "During your turn, nonland permanent cards in your graveyard have retrace."
    );
}

/// Green Goblin's "Each nonland card in your graveyard has mayhem. The mayhem cost is equal to its
/// mana cost." and "Spells you cast from your graveyard cost {2} less to cast."
#[test]
fn granted_mayhem_and_cheaper_graveyard_spells_render_as_their_oracle_sentences() {
    use crate::continuous::{LayerSpec, Modification, RuleChange, SpellCost};
    use crate::effect::Objects;
    use crate::effect::build::nonland;

    static GRANT: LayerSpec = LayerSpec {
        affected: Objects::Everywhere(Filter::All(&[
            nonland(),
            Filter::Whose(&Players::You),
            Filter::InZone(Zone::Graveyard),
        ])),
        condition: None,
        modifications: &[Modification::GrantMayhem],
    };
    static LESS: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::InZone(Zone::Graveyard),
        SpellCost::Less(2),
    );
    static FROM_EXILE: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::All(&[
            Filter::Types(crate::Types::CREATURE),
            Filter::InZone(Zone::Exile),
        ]),
        SpellCost::Less(1),
    );
    assert_eq!(
        render_ability(&Ability::static_ability(&GRANT)),
        "Each nonland card in your graveyard has mayhem. The mayhem cost is equal to its mana cost."
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&LESS)),
        "Spells you cast from your graveyard cost {2} less to cast."
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&FROM_EXILE)),
        "Creature spells you cast from exile cost {1} less to cast."
    );
}

/// Oscorp Industries's "Mayhem", and the same permission with no condition.
#[test]
fn a_land_played_from_its_graveyard_renders_as_its_oracle_line() {
    assert!(render_ability(&Ability::MAYHEM_LAND).starts_with(
        "Mayhem (You may play this card from your graveyard if you discarded it this turn."
    ));
    assert_eq!(
        render_ability(&Ability::play_self_from(Zone::Graveyard)),
        "You may play this card from your graveyard."
    );
}

/// Ethereal Absolution's "Exile target card from an opponent's graveyard", of a card whose
/// definition also records words for its objects, says the graveyard once.
#[test]
fn a_recorded_word_does_not_repeat_the_targets_graveyard() {
    use crate::prelude::{TargetKind, exile, target};

    static OPPONENTS: TargetSpec = TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::Owned(&Players::EachOpponent),
    );
    static EXILE: Effect = exile(target());
    let ability = Ability::activated(Cost::mana(ManaCost::generic(2)))
        .target(&OPPONENTS)
        .effect(&EXILE);
    let text = render_worded(&ability, Wording::of(0).refers(&[(0, Reference::It)]));
    assert_eq!(text, "{2}: Exile target card from an opponent's graveyard.");
}

/// Oscorp Industries's "When this land enters from a graveyard".
#[test]
fn entering_from_a_graveyard_names_no_owner() {
    use crate::trigger::{Subject, TriggerEvent};

    static ENTERS: Trigger = Trigger::of(TriggerEvent::EntersFrom(Zone::Graveyard), Subject::This);
    let text = render_ability(&Ability::triggered(&ENTERS).effect(&GAIN));
    assert!(
        text.ends_with(" enters from a graveyard, you gain 1 life."),
        "{text}"
    );
}

/// Breathless Knight's "if that creature entered from a graveyard or you cast it from a graveyard",
/// beside the same of any player's cast.
#[test]
fn a_creature_cast_from_a_graveyard_names_its_caster() {
    use crate::trigger::{Subject, TriggerEvent};

    static ANYONE: Trigger = Trigger::of(
        TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard),
        Subject::This,
    );
    static YOU: Trigger = ANYONE.whose(Players::You);
    for (trigger, cast) in [(&ANYONE, "was cast"), (&YOU, "you cast it")] {
        let text = render_ability(&Ability::triggered(trigger).effect(&GAIN));
        let asks = format!("if it entered from a graveyard or {cast} from a graveyard, you gain");
        assert!(text.contains(&asks), "{text}");
    }
}

/// Trespasser's Curse's "whenever a creature enchanted player controls enters", and the same of
/// "another creature".
#[test]
fn entering_under_the_enchanted_player_names_that_player() {
    use crate::prelude::creature;

    static A: Trigger =
        Trigger::of(TriggerEvent::Enters, Subject::A(creature())).whose(Players::Enchanted);
    static ANOTHER: Trigger =
        Trigger::of(TriggerEvent::Enters, Subject::Another(creature())).whose(Players::Enchanted);
    for (trigger, who) in [(&A, "a creature"), (&ANOTHER, "another creature")] {
        assert_eq!(
            render_ability(&Ability::triggered(trigger).effect(&GAIN)),
            format!("Whenever {who} enchanted player controls enters, you gain 1 life.")
        );
    }
}

/// Sanitarium Skeleton's "{2}{B}: Return this card from your graveyard to your hand." and a
/// normal battlefield bounce that still returns the permanent to its owner's hand.
#[test]
fn returning_this_card_from_graveyard_renders_graveyard_and_your_hand() {
    use crate::prelude::{Cost, mana, return_to_hand, this};

    static RETURN: Effect = return_to_hand(this());
    let graveyard = Ability::activated(Cost::mana(mana("{2}{B}")))
        .in_graveyard()
        .effect(&RETURN);
    assert_eq!(
        render_ability(&graveyard),
        "{2}{B}: Return this card from your graveyard to your hand."
    );

    let battlefield = Ability::activated(Cost::mana(mana("{3}"))).effect(&RETURN);
    assert_eq!(
        render_ability(&battlefield),
        "{3}: Return this permanent to its owner's hand."
    );
}

/// Ghoulcaller's Accomplice's "{3}{B}, Exile this card from your graveyard: ..." cost.
#[test]
fn exiling_this_card_from_graveyard_renders_its_graveyard_zone() {
    use crate::cost::{Cost, CostAction, CostPart};
    use crate::prelude::{draw, mana, you};

    static DRAW: Effect = draw(you(), 1);
    let graveyard = Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&DRAW);
    assert_eq!(
        render_ability(&graveyard),
        "{1}{U}, Exile this card from your graveyard: Draw a card."
    );
}

/// Say Its Name's cost of the card and two others from the graveyard, and its search of the
/// zones its player chooses among three.
#[test]
fn a_card_exiled_with_others_searches_the_zones_its_player_chooses() {
    static SEARCH: Effect = Effect::SearchZones {
        searcher: Players::You,
        owner: &Players::You,
        zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
        filter: Filter::Named("Altanak, the Thrice-Called"),
        count: Amount::Fixed(1),
        found: Found::OntoBattlefield,
        either: true,
    };
    static PARTS: [CostPart; 2] = [
        CostPart::EXILE,
        CostPart::exile_other(2, Zone::Graveyard, Filter::Named("Say Its Name")),
    ];
    let cost = Cost::of(ManaCost::NONE, &PARTS);
    assert_eq!(
        render_ability(&Ability::activated(cost).in_graveyard().effect(&SEARCH)),
        "Exile this card and two other cards named Say Its Name from your graveyard: Search \
         your graveyard, hand, and/or library for a card named Altanak, the Thrice-Called and \
         put it onto the battlefield. If you search your library this way, shuffle."
    );
}

/// Floodpits Drowner's "Shuffle this creature and target creature ... into their owners'
/// libraries".
#[test]
fn two_permanents_shuffled_away_go_to_their_owners_libraries() {
    static BOTH: Objects = Objects::And(&Objects::This, &Objects::Target(SpecIx::new(0)));
    static SHUFFLE: Effect = Effect::ShuffleInto {
        player: Players::OwnerOf(BOTH),
        cards: BOTH,
    };
    static CREATURE: TargetSpec = TargetSpec::creature();
    let cost = Cost::of(ManaCost::NONE, &[CostPart::TAP]);
    let text = render_ability(&Ability::activated(cost).target(&CREATURE).effect(&SHUFFLE));
    assert!(text.ends_with("into their owners' libraries."), "{text}");
}
