//! Prowl that a rule change gives spells: "Goblin spells you cast have prowl {1}."

use vellum_card::definition::Shape;
use vellum_card::{
    ChosenKind, Duration, Effect, Governed, Replacement, SubtypeWord, TextChange, TextWords, When,
};
use vellum_kernel::chosen::ChosenValue;

use super::*;

/// The number of the one granted cost of these games.
pub(super) const GIVEN: Castings = Castings::NONE.with_keyed(0);

/// "Goblin spells you cast have prowl {1}."
pub(super) static GIVER: CardDef = vellum_card::card(
    "Test Prowl Giver",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::Subtype(Subtype::Goblin),
            CostKeyword::Prowl,
            ManaCost::generic(1),
        ))])],
);
/// A {4} 2/2 Goblin Zombie that prints no prowl.
static GOBLIN_ZOMBIE: CardDef = vellum_card::card(
    "Test Goblin Zombie",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Goblin, Subtype::Zombie]))],
);
/// A 2/2 Goblin with no mana cost.
static COSTLESS: CardDef = vellum_card::card(
    "Test Costless Goblin",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))],
);
static ZOMBIE: CardDef = vellum_card::card(
    "Test Zombie",
    &[TWO_TWO.subtypes(Subtypes::of(&[Subtype::Zombie]))],
);
/// "Creatures you control are Goblins in addition to their other types. The same is true for
/// creature spells you control and creature cards you own that aren't on the battlefield."
static GOBLIN_MAKER: CardDef = vellum_card::card(
    "Test Goblin Maker",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Goblin)],
        })])],
);
/// The same, for the creature type its controller chose as it entered.
static TYPE_CHOOSER: CardDef = vellum_card::card(
    "Test Type Chooser",
    &[FOUR.types(Types::ENCHANTMENT).abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
    ])],
);

/// "Elf spells you cast cost {1} less to cast.", which names a creature type that no card prints.
static ELF_NAMER: CardDef = vellum_card::card(
    "Test Elf Namer",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Elf),
            SpellCost::Less(1),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &GOBLIN_ZOMBIE,
    &COSTLESS,
    &ZOMBIE,
    &GOBLIN,
    &CHANGELING,
    &BEAR,
    &GOBLIN_MAKER,
    &TYPE_CHOOSER,
    &ELF_NAMER,
    &FAERIE,
]);
const DECK: &Decklist = &[
    (26, LAND.name),
    (2, GIVER.name),
    (2, GOBLIN_ZOMBIE.name),
    (1, COSTLESS.name),
    (2, ZOMBIE.name),
    (1, GOBLIN.name),
    (1, CHANGELING.name),
    (1, BEAR.name),
    (1, GOBLIN_MAKER.name),
    (1, TYPE_CHOOSER.name),
    (1, ELF_NAMER.name),
    (1, FAERIE.name),
];

/// A game where P0 has one land and what gives Goblin spells prowl.
fn given_game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    (g, giver)
}

/// The Zombie shares a type with the Goblin Zombie spell alone. The bear has no creature type.
#[test]
fn any_creature_type_the_given_spell_prints_turns_it_on() {
    for (source, turned_on) in [
        (GOBLIN.name, true),
        (ZOMBIE.name, true),
        (CHANGELING.name, true),
        (BEAR.name, false),
    ] {
        let (mut g, _) = given_game();
        let given = g.give(g.me, GOBLIN_ZOMBIE.name, Zone::Hand);
        let other = g.give(g.me, ZOMBIE.name, Zone::Hand);
        assert!(!offered(&mut g, given, GIVEN), "nothing was dealt damage");
        connects(&mut g, source);
        assert_eq!(offered(&mut g, given, GIVEN), turned_on, "{source}");
        assert!(!offered(&mut g, other, GIVEN), "no Goblin spell");
    }
}

/// See CR 702.73a: a changeling shares a creature type with any source that has one.
#[test]
fn a_spell_of_every_creature_type_needs_a_source_that_has_one() {
    for (source, turned_on) in [(GOBLIN.name, true), (ZOMBIE.name, true), (BEAR.name, false)] {
        let (mut g, _) = given_game();
        let spell = g.give(g.me, CHANGELING.name, Zone::Hand);
        connects(&mut g, source);
        assert_eq!(offered(&mut g, spell, GIVEN), turned_on, "{source}");
    }
}

/// A Zombie card that an effect makes a Goblin spell too is given prowl, and either type counts.
#[test]
fn a_spell_that_an_effect_makes_a_goblin_is_given_prowl() {
    for source in [GOBLIN.name, ZOMBIE.name] {
        let (mut g, _) = given_game();
        let spell = g.give(g.me, ZOMBIE.name, Zone::Hand);
        connects(&mut g, source);
        assert!(!offered(&mut g, spell, GIVEN), "{source}: no Goblin yet");
        g.give(g.me, GOBLIN_MAKER.name, Zone::Battlefield);
        assert!(offered(&mut g, spell, GIVEN), "{source}");
    }
}

/// P0 controls a Test Type Chooser for which they chose `chosen`, or with none, a creature type that
/// no card of the game names.
fn chooses(g: &mut Game, chosen: Option<Subtype>) {
    let chooser = g.give(g.me, TYPE_CHOOSER.name, Zone::Battlefield);
    let number = chosen.map(|chosen| {
        (g.t.subtypes().creature_types())
            .find(|&(_, subtype)| subtype == chosen)
            .unwrap()
            .0
    });
    g.s.choose_anew(chooser, ChosenValue::CreatureType(number))
        .unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
}

/// The Faerie Rogue card prints prowl, and shares with the bear only the type its controller chose:
/// one that a card prints, one that only a rules text names, or one that no card names. A changeling
/// has any of them.
#[test]
fn a_spell_that_prints_prowl_counts_the_type_its_controller_chose() {
    for chosen in [Some(Subtype::Zombie), Some(Subtype::Elf), None] {
        for source in [BEAR.name, CHANGELING.name] {
            let (mut g, _) = given_game();
            chooses(&mut g, chosen);
            let spell = g.give(g.me, FAERIE.name, Zone::Hand);
            assert!(!offered(&mut g, spell, PROWLED), "nothing was dealt damage");
            connects(&mut g, source);
            g.pick(with(spell, PROWLED));
            finish_casting(&mut g, None);
            g.pass_both();
            assert_eq!(g.s.object(spell).zone(), Zone::Battlefield, "{chosen:?}");
        }
    }
}

/// The bear had no creature type as it dealt the damage, before the type was chosen.
#[test]
fn a_type_chosen_after_the_damage_does_not_turn_prowl_on() {
    for chosen in [Some(Subtype::Zombie), Some(Subtype::Elf), None] {
        let (mut g, _) = given_game();
        let spells = [FAERIE.name, CHANGELING.name].map(|name| g.give(g.me, name, Zone::Hand));
        connects(&mut g, BEAR.name);
        chooses(&mut g, chosen);
        assert!(!offered(&mut g, spells[0], PROWLED), "{chosen:?}");
        assert!(!offered(&mut g, spells[1], GIVEN), "{chosen:?}");
    }
}

/// See CR 702.73a: a changeling spell has the type that no card of the game names as well.
#[test]
fn a_spell_of_every_creature_type_shares_a_type_that_no_card_names() {
    let (mut g, _) = given_game();
    chooses(&mut g, None);
    let spell = g.give(g.me, CHANGELING.name, Zone::Hand);
    connects(&mut g, BEAR.name);
    assert!(offered(&mut g, spell, GIVEN));
}

/// With Zombie chosen, the Goblin Zombie spell and the bear share only the chosen type; with Goblin
/// chosen, the Zombie card is a Goblin spell as well.
#[test]
fn a_creature_type_that_a_player_chose_counts() {
    for (chosen, spell) in [
        (Subtype::Zombie, GOBLIN_ZOMBIE.name),
        (Subtype::Goblin, ZOMBIE.name),
    ] {
        let (mut g, _) = given_game();
        chooses(&mut g, Some(chosen));
        let spell = g.give(g.me, spell, Zone::Hand);
        assert!(!offered(&mut g, spell, GIVEN), "nothing was dealt damage");
        connects(&mut g, BEAR.name);
        assert!(offered(&mut g, spell, GIVEN), "{chosen:?}");
    }
}

/// The spell is given prowl as it is proposed, whoever controlled the giver as damage was dealt.
#[test]
fn only_who_controls_the_giver_now_has_its_prowl() {
    let (mut g, giver) = given_game();
    let spell = g.give(g.me, GOBLIN_ZOMBIE.name, Zone::Hand);
    connects(&mut g, GOBLIN.name);
    assert!(offered(&mut g, spell, GIVEN));
    g.s.board().set_controller(giver, g.them);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert!(!offered(&mut g, spell, GIVEN), "another player controls it");
    g.s.board().set_controller(giver, g.me);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert!(offered(&mut g, spell, GIVEN));
    dies(&mut g, giver);
    assert!(!offered(&mut g, spell, GIVEN), "it left the battlefield");
}

/// A card with no mana cost can be cast for an alternative cost (see CR 118.6a), which must be
/// paid.
#[test]
fn a_spell_with_no_mana_cost_is_cast_for_the_prowl_it_is_given() {
    let (mut g, _) = given_game();
    let spell = g.give(g.me, COSTLESS.name, Zone::Hand);
    let second = g.give(g.me, GOBLIN_ZOMBIE.name, Zone::Hand);
    connects(&mut g, GOBLIN.name);
    assert!(!offered(&mut g, spell, Castings::NONE));
    g.pick(with(spell, GIVEN));
    finish_casting(&mut g, None);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    // The one land is tapped.
    assert!(!offered(&mut g, second, GIVEN));
}

/// A modal double-faced card whose front face is an enchantment and whose back face is a Goblin
/// creature.
static MODAL_GOBLIN: CardDef = vellum_card::card_with_shape(
    "Test Modal Goblin",
    Shape::Modal,
    &[
        FOUR.types(Types::ENCHANTMENT)
            .for_shape(Shape::Modal, FaceIx::FRONT),
        TWO_TWO
            .subtypes(Subtypes::of(&[Subtype::Goblin]))
            .for_shape(Shape::Modal, FaceIx::BACK),
    ],
);

/// A back face given prowl is offered it when a source sharing one of that face's creature types
/// dealt combat damage, even when the front face is not a creature.
#[test]
fn a_back_face_given_prowl_checks_that_faces_creature_types() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &GIVER, &MODAL_GOBLIN, &GOBLIN, &ZOMBIE]);
    const DECK: &Decklist = &[
        (26, LAND.name),
        (1, GIVER.name),
        (1, MODAL_GOBLIN.name),
        (1, GOBLIN.name),
        (1, ZOMBIE.name),
    ];
    let back = |slot| Opt::cast(slot, FaceIx::BACK, GIVEN);
    for (source, turned_on) in [(GOBLIN.name, true), (ZOMBIE.name, false)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, LAND.name, Zone::Battlefield);
        g.give(g.me, GIVER.name, Zone::Battlefield);
        let modal = g.give(g.me, MODAL_GOBLIN.name, Zone::Hand);
        assert!(index_of(&g.current(), back(modal)).is_none());
        connects(&mut g, source);
        assert_eq!(
            index_of(&g.current(), back(modal)).is_some(),
            turned_on,
            "{source}"
        );
        assert!(!offered(&mut g, modal, GIVEN), "front face is no creature");
    }
}

/// "Change the text of target permanent by replacing all instances of one creature type with
/// another. The new creature type can't be Wall."
static TEXT_CHANGER: CardDef = vellum_card::card(
    "Test Text Changer",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&vellum_card::effect::build::change_text(
                target(),
                TextWords::CreatureTypesButWall,
                Duration::Indefinite,
            ))])],
);

/// When a text-changing effect changes a giver's creature type word from Goblin to Zombie, the
/// game must note Zombie combat damage so the changed giver offers prowl to a Zombie spell.
#[test]
fn a_giver_whose_text_changed_notes_the_new_creature_type() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &GIVER, &TEXT_CHANGER, &ZOMBIE]);
    const DECK: &Decklist = &[
        (26, LAND.name),
        (1, GIVER.name),
        (1, TEXT_CHANGER.name),
        (2, ZOMBIE.name),
    ];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    let spell = g.give(g.me, ZOMBIE.name, Zone::Hand);
    let source = g.s.definition(giver).record(&g.t).0;
    let of = g.s.object_ref(giver);
    g.s.start_effect(
        source,
        vellum_kernel::state::Continuous::Text(
            of,
            TextChange::of_subtypes(Subtype::Goblin, Subtype::Zombie),
        ),
        crate::facade::state::Duration::Indefinite,
    )
    .unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert!(!offered(&mut g, spell, GIVEN), "no combat damage yet");
    connects(&mut g, ZOMBIE.name);
    assert!(offered(&mut g, spell, GIVEN));
}

/// "Vampire spells you cast have prowl {1}."
static VAMPIRE_GIVER: CardDef = vellum_card::card(
    "Test Vampire Prowl Giver",
    &[FOUR
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have(
            Players::You,
            Filter::Subtype(Subtype::Vampire),
            CostKeyword::Prowl,
            ManaCost::generic(1),
        ))])],
);

/// "You may cast a creature spell from your graveyard once this turn. It's a Vampire in addition
/// to its other types."
static GRAVE_VAMPIRE: CardDef = vellum_card::card(
    "Test Grave Vampire",
    &[Face::EMPTY
        .cost(ManaCost::generic(1))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::ChangeRule {
            rule: &RuleChange {
                players: Players::You,
                what: Governed::CastOnceFromGraveyard {
                    spells: Filter::Types(Types::CREATURE),
                    enters_with: None,
                    changed: &[Modification::AddSubtypeWord(SubtypeWord::new(
                        Subtype::Vampire,
                    ))],
                },
                when: When::AsUsual,
            },
            duration: Duration::EndOfTurn,
        })])],
);

/// A subtype added by a graveyard casting permission is noted by the game, so a Zombie source
/// dealing combat damage turns on prowl given by "Vampire spells you cast have prowl {1}."
#[test]
fn a_subtype_added_by_a_graveyard_permission_is_noted() {
    static CARDS: CardTable =
        CardTable::new(&[&LAND, &VAMPIRE_GIVER, &GRAVE_VAMPIRE, &ZOMBIE, &GOBLIN]);
    const DECK: &Decklist = &[
        (26, LAND.name),
        (1, VAMPIRE_GIVER.name),
        (1, GRAVE_VAMPIRE.name),
        (2, ZOMBIE.name),
        (1, GOBLIN.name),
    ];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, VAMPIRE_GIVER.name, Zone::Battlefield);
    let perm = g.give(g.me, GRAVE_VAMPIRE.name, Zone::Hand);
    g.pick(with(perm, Castings::NONE));
    finish_casting(&mut g, None);
    g.pass_both();
    let spell = g.give(g.me, ZOMBIE.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell, GIVEN), "no combat damage yet");
    connects(&mut g, ZOMBIE.name);
    assert!(offered(&mut g, spell, GIVEN));
}
