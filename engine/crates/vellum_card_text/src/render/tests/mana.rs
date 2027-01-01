use crate::prelude::{
    Ability, Amount, Effect, PaidAmount, add_mana_in_any_combination, add_mana_of_one_color, draw,
    sequence, you,
};
use crate::render::render_ability;

#[test]
fn added_mana_in_any_combination_precedes_the_draw_in_oracle_text() {
    static EFFECT: crate::Effect = sequence(&[
        add_mana_in_any_combination(you(), Amount::Fixed(2)),
        draw(you(), 1),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "Add two mana in any combination of colors. Draw a card."
    );
}

/// Narset's Rebuke: mana of several kinds between two other instructions is one addition.
#[test]
fn mana_of_several_kinds_is_said_as_one_among_other_instructions() {
    use crate::prelude::{ManaColor, add_mana_of_kind, gain_life};
    static EFFECT: crate::Effect = sequence(&[
        gain_life(you(), 5),
        add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(1)),
        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
        draw(you(), 1),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "You gain 5 life. Add {U}{R}. Draw a card."
    );
}

#[test]
fn mana_abilities_render_large_choices_as_any_combination() {
    use crate::prelude::{Cost, ManaColor, Term};
    static FIVE_COLORS: [Term; 1] = [Term::each_of(0b1_1111, 2)];
    static THREE_COLORS: [Term; 1] = [Term::each_of(
        (1 << ManaColor::Blue.index())
            | (1 << ManaColor::Black.index())
            | (1 << ManaColor::Red.index()),
        2,
    )];
    assert_eq!(
        render_ability(&Ability::mana_of(Cost::TAP, &FIVE_COLORS)),
        "{T}: Add two mana in any combination of colors."
    );
    assert_eq!(
        render_ability(&Ability::mana_of(Cost::TAP, &THREE_COLORS)),
        "{T}: Add two mana in any combination of {U}, {B}, and/or {R}."
    );
}

/// Eldrazi Temple's restricted mana, which pays for spells and for abilities of colorless
/// Eldrazi, and a colored spell.
#[test]
fn restricted_mana_for_spells_and_abilities_renders_as_its_oracle_text() {
    use crate::prelude::{AlsoPays, Filter, ManaRestriction, ManaSet, Subtype};
    const COLORLESS_ELDRAZI: Filter =
        Filter::All(&[Filter::Subtype(Subtype::Eldrazi), Filter::Colorless]);
    static ELDRAZI: ManaRestriction = ManaRestriction {
        cast: COLORLESS_ELDRAZI,
        from: crate::ZoneSet::ALL,
        also: AlsoPays::AbilitiesOf(&COLORLESS_ELDRAZI),
        rider: None,
    };
    static NOT_NONARTIFACT: ManaRestriction = ManaRestriction {
        cast: Filter::Types(crate::Types::ARTIFACT),
        from: crate::ZoneSet::ALL,
        also: AlsoPays::Everything,
        rider: None,
    };
    static COLORED: ManaRestriction = ManaRestriction {
        cast: Filter::Colored,
        from: crate::ZoneSet::ALL,
        also: AlsoPays::Nothing,
        rider: None,
    };
    let two = ManaSet {
        colors: 1 << 5,
        amount: 2,
    };
    assert_eq!(
        render_ability(&Ability::tap_for_mana(two).spent_only(&ELDRAZI)),
        "{T}: Add {C}{C}. Spend this mana only to cast colorless Eldrazi spells or activate \
         abilities of colorless Eldrazi."
    );
    assert_eq!(
        render_ability(&Ability::tap_for_mana(two).spent_only(&COLORED)),
        "{T}: Add {C}{C}. Spend this mana only to cast spells that are one or more colors."
    );
    assert_eq!(
        render_ability(&Ability::tap_for_mana(two).spent_only(&NOT_NONARTIFACT)),
        "{T}: Add {C}{C}. This mana can't be spent to cast a nonartifact spell."
    );
}

/// Mana for artifact spells and for any ability says "to" before each and names no source.
#[test]
fn mana_for_any_ability_names_no_source() {
    use crate::prelude::{AlsoPays, Filter, ManaColor, ManaRestriction, ManaSet, Types, creature};
    static ANY_ABILITY: ManaRestriction = ManaRestriction {
        cast: Filter::Types(Types::ARTIFACT),
        from: crate::ZoneSet::ALL,
        also: AlsoPays::AbilitiesOfSources(&Filter::Any),
        rider: None,
    };
    static OF_CREATURES: ManaRestriction = ManaRestriction {
        also: AlsoPays::AbilitiesOfSources(&creature()),
        ..ANY_ABILITY
    };
    let red = ManaSet::one(ManaColor::Red);
    assert_eq!(
        render_ability(&Ability::tap_for_mana(red).spent_only(&ANY_ABILITY)),
        "{T}: Add {R}. Spend this mana only to cast an artifact spell or to activate an ability."
    );
    assert_eq!(
        render_ability(&Ability::tap_for_mana(red).spent_only(&OF_CREATURES)),
        "{T}: Add {R}. Spend this mana only to cast an artifact spell or activate an ability of a \
         creature source."
    );
}

/// Carnelian Orb of Dragonkind's mana, which pays for anything and gives a Dragon creature spell
/// haste.
#[test]
fn mana_that_gives_a_spell_haste_renders_as_its_oracle_text() {
    use crate::prelude::{
        AlsoPays, Duration, Filter, Keywords, ManaRestriction, ManaSet, Modification, Rider,
        Subtype,
    };
    static DRAGON_HASTE: ManaRestriction = ManaRestriction {
        cast: Filter::Any,
        from: crate::ZoneSet::ALL,
        also: AlsoPays::Everything,
        rider: Some(Rider::Gains {
            spells: Filter::All(&[
                Filter::Types(crate::Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
            ]),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
            duration: Duration::EndOfTurn,
        }),
    };
    let red = ManaSet {
        colors: 1 << 3,
        amount: 1,
    };
    assert_eq!(
        render_ability(&Ability::tap_for_mana(red).spent_only(&DRAGON_HASTE)),
        "{T}: Add {R}. If that mana is spent on a Dragon creature spell, it gains haste until end \
         of turn."
    );
}

/// Ugin's Labyrinth's mana ability: two colorless mana with a card exiled with it, else one.
#[test]
fn a_product_that_doubles_under_a_condition_says_instead_after_the_mana() {
    use crate::prelude::{Comparison, Cost, ManaColor, Objects, Term};
    static TERMS: [Term; 1] = [Term::counted(
        ManaColor::Colorless,
        Amount::If {
            condition: &crate::Condition::Compare(
                Amount::Count(&Objects::ExiledWithThis),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            then: &Amount::Fixed(2),
            otherwise: &Amount::Fixed(1),
        },
    )];
    assert_eq!(
        render_ability(&Ability::mana_of(Cost::TAP, &TERMS)),
        "{T}: Add {C}. If a card is exiled with this permanent, add {C}{C} instead."
    );
}

/// Gemstone Caverns's mana ability: one mana of any color with a luck counter on it, else
/// one colorless mana.
#[test]
fn a_product_that_changes_kind_under_a_condition_says_instead_before_the_mana() {
    use crate::prelude::{Comparison, Cost, CounterKind, Kinds, Objects, Term};
    static LUCKY: crate::Condition = crate::Condition::Compare(
        Amount::Counters(Objects::This, CounterKind::Luck),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    static TERMS: [Term; 2] = [
        Term {
            kinds: Kinds::Fixed(1 << 5),
            amount: Amount::If {
                condition: &LUCKY,
                then: &Amount::Fixed(0),
                otherwise: &Amount::Fixed(1),
            },
            uniform: false,
        },
        Term {
            kinds: Kinds::Fixed(0b1_1111),
            amount: Amount::If {
                condition: &LUCKY,
                then: &Amount::Fixed(1),
                otherwise: &Amount::Fixed(0),
            },
            uniform: true,
        },
    ];
    assert_eq!(
        render_ability(&Ability::mana_of(Cost::TAP, &TERMS)),
        "{T}: Add {C}. If this permanent has a luck counter on it, instead add one mana of \
         any color."
    );
}

/// Mox Opal's metalcraft ability.
#[test]
fn a_mana_ability_with_a_condition_says_when_it_may_be_activated() {
    use crate::prelude::{Comparison, Cost, Filter, ManaSet, Objects, Players, Types, Zone};
    static ABILITY: Ability =
        Ability::mana(Cost::TAP, ManaSet::any_color(1)).only_if(&crate::Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ));
    assert_eq!(
        render_ability(&ABILITY),
        "{T}: Add one mana of any color. Activate only if you control three or more artifacts."
    );
}

/// Gray Merchant of Asphodel's X, and a devotion to two colors.
#[test]
fn devotion_renders_as_the_players_devotion_to_its_colors() {
    use crate::prelude::{Colors, Players};
    static ONE: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Devotion {
            players: Players::You,
            colors: Colors::BLACK,
        },
    };
    static TWO: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Devotion {
            players: Players::You,
            colors: Colors(Colors::WHITE.0 | Colors::BLACK.0),
        },
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&ONE)),
        "You gain life equal to your devotion to black."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&TWO)),
        "You gain life equal to your devotion to white and black."
    );
}

/// Ancient Tomb's and Adarkar Wastes' mana abilities, which deal damage after their mana
/// ([`Ability::mana_then`]). The Wastes' second ability adds either color, so it is not printed
/// on one line with its {C}.
#[test]
fn a_mana_ability_that_deals_damage_renders_as_its_oracle_text() {
    use super::{one_face, render};
    use crate::characteristics::Types;
    use crate::definition::{CardDef, Face};
    use crate::prelude::{Cost, ManaColor, ManaSet, add_mana, deal_damage_to};
    static TOMB: CardDef = one_face(
        "Ancient Tomb",
        &[Face::EMPTY
            .types(Types::LAND)
            .abilities(&[Ability::mana_then(
                Cost::TAP,
                &sequence(&[
                    add_mana(you(), ManaSet::of(ManaColor::Colorless, 2)),
                    deal_damage_to(you(), 2),
                ]),
            )])],
    );
    static WASTES: CardDef = one_face(
        "Adarkar Wastes",
        &[Face::EMPTY.types(Types::LAND).abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana_then(
                Cost::TAP,
                &sequence(&[
                    add_mana(
                        you(),
                        ManaSet {
                            colors: 1 << ManaColor::White as u8 | 1 << ManaColor::Blue as u8,
                            amount: 1,
                        },
                    ),
                    deal_damage_to(you(), 1),
                ]),
            ),
        ])],
    );
    assert_eq!(
        render(&TOMB),
        "{T}: Add {C}{C}. This land deals 2 damage to you."
    );
    assert_eq!(
        render(&WASTES),
        "{T}: Add {C}.\n{T}: Add {W} or {U}. This land deals 1 damage to you."
    );
}

/// Simian Spirit Guide's mana ability, which works only in its owner's hand.
#[test]
fn a_mana_ability_of_a_card_in_a_hand_exiles_this_card_from_your_hand() {
    use crate::prelude::{Cost, CostAction, CostPart, ManaColor, ManaSet};
    let ability = Ability::mana(
        Cost::of_parts(&[CostPart::This(CostAction::Exile)]),
        ManaSet::one(ManaColor::Red),
    )
    .in_hand();
    assert_eq!(
        render_ability(&ability),
        "Exile this card from your hand: Add {R}."
    );
}

#[test]
fn one_color_mana_renders_fixed_and_variable_amounts() {
    static FIXED: Effect = add_mana_of_one_color(you(), Amount::Fixed(4));
    static X: Effect = add_mana_of_one_color(you(), Amount::X);
    assert_eq!(
        render_ability(&Ability::spell().effect(&FIXED)),
        "Add four mana of any one color."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&X)),
        "Add X mana of any one color."
    );
}

/// Creeping Peeper's, Overgrown Zealot's, Smoky Lounge's, Tin Street Gossip's and Qarsi Deceiver's
/// mana kept for special actions.
#[test]
fn mana_for_special_actions_renders_as_its_oracle_text() {
    use crate::prelude::{
        ActionSet, AlsoPays, Filter, ManaRestriction, ManaSet, Subtype, Types, ZoneSet,
    };
    static PEEPER: ManaRestriction = ManaRestriction {
        cast: Filter::Types(Types::ENCHANTMENT),
        from: ZoneSet::ALL,
        also: AlsoPays::SpecialActions(ActionSet::UNLOCK_DOOR.union(ActionSet::TURN_FACE_UP)),
        rider: None,
    };
    static ZEALOT: ManaRestriction = ManaRestriction {
        cast: Filter::AnyOf(&[]),
        also: AlsoPays::SpecialActions(ActionSet::TURN_FACE_UP),
        ..PEEPER
    };
    static LOUNGE: ManaRestriction = ManaRestriction {
        cast: Filter::Subtype(Subtype::Room),
        also: AlsoPays::SpecialActions(ActionSet::UNLOCK_DOOR),
        ..PEEPER
    };
    static GOSSIP: ManaRestriction = ManaRestriction {
        cast: Filter::FaceDown,
        also: AlsoPays::SpecialActions(ActionSet::TURN_CREATURE_FACE_UP),
        ..PEEPER
    };
    static DECEIVER: ManaRestriction = ManaRestriction {
        cast: Filter::All(&[Filter::FaceDown, Filter::Types(Types::CREATURE)]),
        also: AlsoPays::SpecialActions(ActionSet::MANIFEST_MANA_COST.union(ActionSet::MORPH_COST)),
        ..PEEPER
    };
    let renders = |amount, restriction, spent| {
        let ability = Ability::tap_for_mana(ManaSet::any_color(amount)).spent_only(restriction);
        let text = render_ability(&ability);
        assert!(text.ends_with(spent), "{text}");
    };
    renders(
        1,
        &PEEPER,
        "Spend this mana only to cast an enchantment spell, unlock a door, or turn a permanent \
         face up.",
    );
    renders(
        2,
        &ZEALOT,
        "Spend this mana only to turn permanents face up.",
    );
    renders(
        2,
        &LOUNGE,
        "Spend this mana only to cast Room spells and unlock doors.",
    );
    renders(
        2,
        &GOSSIP,
        "Spend this mana only to cast face-down spells or to turn creatures face up.",
    );
    renders(
        1,
        &DECEIVER,
        "Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a \
         manifested creature face up, or pay a morph cost.",
    );
}

#[test]
fn a_change_to_unlock_costs_renders_as_its_oracle_text() {
    use crate::prelude::{Players, RuleChange, SpellCost};
    static LESS: RuleChange = RuleChange::unlock_costs(Players::You, SpellCost::Less(1));
    assert_eq!(
        render_ability(&Ability::rule_change(&LESS)),
        "Unlock costs you pay cost {1} less."
    );
}

/// Omnath, Locus of All's: the card looked at, how many colored symbols it has, and mana in its
/// colors.
#[test]
fn mana_in_a_cards_own_colors_names_the_card() {
    use crate::prelude::{
        Condition, Players, add_mana_in_any_combination_of, if_then, look_at, those, top_of_library,
    };
    static EFFECT: crate::Effect = sequence(&[
        look_at(you(), top_of_library(&Players::You, 1)),
        if_then(
            Condition::ColoredManaSymbolsAtLeast(those(), 3),
            &add_mana_in_any_combination_of(you(), those(), Amount::Fixed(3)),
        ),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&EFFECT)),
        "Look at the top card of your library. If it has three or more colored mana symbols in \
         its mana cost, add three mana in any combination of its colors."
    );
}

/// Mana in a combination of some colors that is kept, for a number the trigger carries.
#[test]
fn kept_mana_in_a_combination_says_how_long_it_is_kept() {
    use crate::prelude::{Colors, Duration, add_kept_mana_in_colors};
    static UNTIL_TURN: Effect = add_kept_mana_in_colors(
        you(),
        Amount::Carried,
        Colors::RED.union(Colors::GREEN),
        Duration::EndOfTurn,
    );
    static UNTIL_COMBAT: Effect = add_kept_mana_in_colors(
        you(),
        Amount::Fixed(2),
        Colors::RED.union(Colors::GREEN),
        Duration::EndOfCombat,
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&UNTIL_TURN)),
        "Add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't \
         lose this mana as steps and phases end."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&UNTIL_COMBAT)),
        "Add two mana in any combination of {R} and/or {G}. Until end of combat, you don't lose \
         this mana as steps and phases end."
    );
}

/// A snow symbol is printed last in a cost, and "{S}" is also what a spell calls the snow mana spent
/// to cast it: Frostpeak Yeti, Graven Lore and Berg Strider.
#[test]
fn snow_symbols_render_in_costs_and_as_the_mana_spent() {
    use crate::prelude::{Condition, gain_life, mana};
    static AMOUNT: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Paid(PaidAmount::SnowManaSpent),
    };
    static ONE: Effect = gain_life(you(), 1);
    static IF: Effect = Effect::If {
        condition: Condition::SpentSnowMana,
        then: &ONE,
        otherwise: None,
    };
    for cost in ["{S}", "{1}{S}", "{S}{S}{S}", "{X}{S}", "{2}{G}{S}{S}"] {
        assert_eq!(crate::mana_text(mana(cost)), cost);
    }
    assert_eq!(
        render_ability(&Ability::spell().effect(&AMOUNT)),
        "You gain life equal to the amount of {S} spent to cast this spell."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&IF)),
        "If {S} was spent to cast this spell, you gain 1 life."
    );
}

/// Draugr Necromancer's permission, and what Boreal Outrider asks of a spell.
#[test]
fn snow_mana_of_any_color_and_of_a_spells_own_colors() {
    use crate::prelude::{
        Condition, CounterKind, Filter, Governed, Players, RuleChange, Trigger, Types, When,
        gain_life,
    };
    static RULE: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::CastFromExile {
            cards: Filter::All(&[
                Filter::Owned(&Players::EachOpponent),
                Filter::WithCounter(Some(CounterKind::Ice)),
            ]),
            snow_as_any_color: true,
        },
        when: When::AsUsual,
    };
    static CREATURES: Trigger = Trigger::casts(Players::You, Filter::Types(Types::CREATURE));
    static ONE: Effect = gain_life(you(), 1);
    assert_eq!(
        render_ability(&Ability::rule_change(&RULE)),
        "You may cast spells from among cards in exile your opponents own with ice counters on \
         them, and you may spend mana from snow sources as though it were mana of any color to \
         cast those spells."
    );
    let outrider = Ability::triggered(&CREATURES)
        .only_if(&Condition::SpentSnowManaOfSpellsColor)
        .effect(&ONE);
    assert_eq!(
        render_ability(&outrider),
        "Whenever you cast a creature spell, if {S} of any of that spell's colors was spent to \
         cast it, you gain 1 life."
    );
}

/// Elite Arcanist's X is said after the effect, and not at all once the mana it comes to is known.
#[test]
fn an_x_the_text_defines_gives_way_to_the_mana_it_comes_to() {
    use crate::prelude::{exiled_with_this, may_cast_any_number_of_copies};
    use crate::{CastTerms, Cost, CostPart, Face, FaceIx, ManaCost, Types, Words};
    static COPIES: Effect =
        may_cast_any_number_of_copies(you(), exiled_with_this(), &CastTerms::FREE);
    static ABILITIES: [Ability; 1] = [Ability::activated(Cost::of_parts(&[
        CostPart::GenericMana(&Amount::ManaValue(exiled_with_this())),
        CostPart::TAP,
    ]))
    .effect(&COPIES)];
    static CARD: crate::CardDef = crate::prelude::card(
        "Test Arcanist",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&ABILITIES)],
    );
    let said = "{T}: Copy the exiled card. You may cast the copy without paying its mana cost.";
    assert_eq!(
        render_ability(&ABILITIES[0]),
        format!("{{X}}, {said} X is the mana value of the exiled card.")
    );
    let two = ManaCost::generic(2);
    let words = Words::NONE;
    assert_eq!(
        crate::render::render_activation_of(&CARD, FaceIx::FRONT, &ABILITIES[0], &words, two),
        format!("{{2}}, {said}")
    );
}

/// A prompt words a cost a part at a time, naming the object as the card's text does.
#[test]
fn one_part_of_an_activation_cost_names_the_card_as_its_text_does() {
    use crate::{Cost, CostAction, CostPart, Face, FaceIx, Types};
    const PARTS: &[CostPart] = &[CostPart::This(CostAction::ReturnToHand), CostPart::Life(2)];
    static ABILITIES: [Ability; 1] = [Ability::activated(Cost::of_parts(PARTS))];
    static CARD: crate::CardDef = crate::prelude::card(
        "Test Wisp",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&ABILITIES)],
    );
    let part =
        |part| crate::render::render_activation_part(&CARD, FaceIx::FRONT, &ABILITIES[0], part);
    assert_eq!(
        part(PARTS[0]).as_deref(),
        Some("Return this creature to its owner's hand")
    );
    assert_eq!(part(PARTS[1]).as_deref(), Some("Pay 2 life"));
}

/// Belt of Giant Strength's reduction reads the target's power, and Robe of the Archmagi's second
/// equip ability takes a creature of any of three types.
#[test]
fn equip_lines_name_the_targets_power_and_several_types() {
    use crate::Subtype;
    use crate::prelude::{Filter, Players, TargetSpec, Types, mana, target};
    static CASTERS: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Shaman),
            Filter::Subtype(Subtype::Warlock),
            Filter::Subtype(Subtype::Wizard),
        ]),
    ]))];
    static CASTERS_ONLY: Ability = Ability::equip_quality(&CASTERS, mana("{1}"));
    static BY_POWER: Ability = Ability::equip(mana("{10}")).costs_less_by(&Amount::Power(target()));
    assert_eq!(
        render_ability(&CASTERS_ONLY),
        "Equip Shaman, Warlock, or Wizard {1}"
    );
    assert_eq!(
        render_ability(&BY_POWER),
        "Equip {10}. This ability costs {X} less to activate, where X is the power of the \
         creature it targets."
    );
}

/// Bludgeon Brawl gives an artifact "equip {X}", where X is that artifact's mana value. The mana it
/// comes to takes the place of X once it is known.
#[test]
fn an_equip_cost_of_a_mana_value_says_what_x_is() {
    use crate::{Cost, CostPart, Face, FaceIx, ManaCost, Objects, Types, Words};
    static ABILITIES: [Ability; 1] = [Ability::equip_for(Cost::part(&CostPart::GenericMana(
        &Amount::ManaValue(Objects::This),
    )))];
    static CARD: crate::CardDef = crate::prelude::card(
        "Test Bludgeon",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&ABILITIES)],
    );
    assert_eq!(
        render_ability(&ABILITIES[0]),
        "Equip {X}. X is the mana value of this permanent."
    );
    for (mana, said) in [(0, "Equip {0}"), (3, "Equip {3}")] {
        let mana = ManaCost::generic(mana);
        let words = Words::NONE;
        assert_eq!(
            crate::render::render_activation_of(&CARD, FaceIx::FRONT, &ABILITIES[0], &words, mana),
            said
        );
    }
}

/// Two mana abilities under one condition are one sentence that says it once, and stay apart from
/// one without the condition. Two that each work once a turn are not one ability that does.
#[test]
fn mana_abilities_are_joined_only_under_the_same_restrictions() {
    use crate::definition::{Face, card};
    use crate::prelude::{Condition, ManaColor, ManaSet, Types, this};
    use crate::render::render;
    const NEW: Condition = Condition::EnteredThisTurn(this());
    const fn tap(color: ManaColor) -> Ability {
        Ability::tap_for_mana(ManaSet::one(color))
    }
    static CONDITIONAL: crate::CardDef = card(
        "Test Conditional Land",
        &[Face::EMPTY.types(Types::LAND).abilities(&[
            tap(ManaColor::Colorless),
            tap(ManaColor::Black).only_if(&NEW),
            tap(ManaColor::Red).only_if(&NEW),
        ])],
    );
    static LIMITED: crate::CardDef = card(
        "Test Limited Land",
        &[Face::EMPTY.types(Types::LAND).abilities(&[
            tap(ManaColor::Black).once_each_turn(),
            tap(ManaColor::Red).once_each_turn(),
        ])],
    );
    assert_eq!(
        render(&CONDITIONAL),
        "{T}: Add {C}.\n{T}: Add {B} or {R}. Activate only if this land entered this turn."
    );
    assert_eq!(render(&LIMITED).lines().count(), 2);
}

/// Mana abilities that other players have a part in, and one that counts X plus one.
#[test]
fn mana_abilities_with_other_players_render_as_their_oracle_text() {
    use crate::prelude::{
        Condition, Cost, CostPart, CounterKind, ManaColor, ManaSet, Players, Term, TurnPoint,
        TurnStep, add_mana, mana, unless_any,
    };
    static UNLESS_PAID: Effect = unless_any(
        &add_mana(you(), ManaSet::any_color(1)),
        Players::EachPlayer,
        Cost::mana(mana("{1}")),
    );
    static CHARGE: [CostPart; 1] = [CostPart::remove(CounterKind::Charge)];
    static BEFORE_END: Condition = Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::BeforeStep(TurnStep::End),
    };
    static X_AND_ONE: [Term; 1] = [Term::counted(
        ManaColor::Colorless,
        Amount::Plus(1, &Amount::X),
    )];
    static TAP_AND_REMOVE: [CostPart; 2] = [CostPart::TAP, CostPart::remove_x(CounterKind::Charge)];
    assert_eq!(
        render_ability(&Ability::mana_then(Cost::TAP, &UNLESS_PAID).as_an_instant()),
        "{T}: Choose a color. Add one mana of that color unless any player pays {1}. Activate only \
         as an instant."
    );
    let shared =
        Ability::mana(Cost::of_parts(&CHARGE), ManaSet::one(ManaColor::Colorless)).any_player();
    assert!(render_ability(&shared).ends_with("Add {C}. Any player may activate this ability."));
    assert!(render_ability(&shared.only_if(&BEFORE_END)).ends_with(
        "Add {C}. Any player may activate this ability but only during their turn before the end \
         step."
    ));
    assert!(
        render_ability(&Ability::mana_of(
            Cost::of_parts(&TAP_AND_REMOVE),
            &X_AND_ONE
        ))
        .ends_with("Add an amount of {C} equal to X plus one.")
    );
}

/// "Your graveyard" is said only of mana that asks for a card its caster owns, so a definition that
/// leaves the owner out differs from its Oracle text.
#[test]
fn mana_for_spells_from_your_graveyard_asks_who_owns_the_card() {
    use crate::prelude::{AlsoPays, Filter, ManaRestriction, ManaSet, Players};
    static YOURS: ManaRestriction = ManaRestriction {
        cast: Filter::Owned(&Players::You),
        from: crate::ZoneSet::GRAVEYARD,
        also: AlsoPays::Nothing,
        rider: None,
    };
    static ANYONES: ManaRestriction = ManaRestriction {
        cast: Filter::Any,
        ..YOURS
    };
    let of_any_color = |amount, restriction| {
        render_ability(&Ability::tap_for_mana(ManaSet::any_color(amount)).spent_only(restriction))
    };
    assert!(
        of_any_color(1, &YOURS)
            .ends_with("Spend this mana only to cast a spell from your graveyard.")
    );
    assert!(
        of_any_color(2, &YOURS)
            .ends_with("Spend this mana only to cast spells from your graveyard.")
    );
    assert!(
        of_any_color(1, &ANYONES)
            .ends_with("Spend this mana only to cast a spell from a graveyard.")
    );
}
