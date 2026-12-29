use crate::prelude::{
    Ability, ChosenKind, Colors, Duration, Effect, Filter, Governed, LayerSpec, Modification,
    Objects, Players, Protection, RuleChange, SparedAuras, Subtype, Supertypes, Types, When, Zone,
    change_rule, mana_value_at_least, modify, permanents, sequence, this,
};
use crate::render::render_ability;

const fn given(affected: Objects, modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected,
        condition: None,
        modifications,
    }
}

/// Protection from each quality ([`Protection`]), as a card that has it prints it: Emrakul, the
/// Aeons Torn's colored spells, Beloved Chaplain's creatures, Emrakul, the Promised End's
/// instants, Tel-Jilad Chosen's artifacts, Sword of Wealth and Power's sorceries, Emrakul, the World Anew's spells and permanents that
/// were cast this turn, Progenitus's everything, Guardian of the Guildpact's monocolored,
/// Stonecoil Serpent's multicolored, Mistmeadow Skulk's mana value, Ronom Hulk's snow, Kitsune
/// Riftwalker's Arcane, Elite Inquisitor's Werewolves, Shoreline Raider's Kavu, Iridescent
/// Angel's each color, and Phyrexian Crusader's red and white.
#[test]
fn protection_from_a_quality_renders_as_its_oracle_words() {
    macro_rules! protection {
        ($from:expr) => {
            Ability::static_ability(&given(this(), &[Modification::AddProtection($from)]))
        };
    }
    static CASES: [(Ability, &str); 17] = [
        (
            protection!(Protection::From(&Filter::All(&[
                Filter::InZone(Zone::Stack),
                Filter::Colored
            ]))),
            "Protection from spells that are one or more colors",
        ),
        (
            protection!(Protection::From(&Filter::InZone(Zone::Stack))),
            "Protection from spells",
        ),
        (
            protection!(Protection::PermanentsCastThisTurn),
            "Protection from permanents that were cast this turn",
        ),
        (
            protection!(Protection::From(&Filter::Types(Types::CREATURE))),
            "Protection from creatures",
        ),
        (
            protection!(Protection::From(&Filter::Types(Types::INSTANT))),
            "Protection from instants",
        ),
        (
            protection!(Protection::From(&Filter::Types(Types::ARTIFACT))),
            "Protection from artifacts",
        ),
        (
            protection!(Protection::From(&Filter::Types(Types::SORCERY))),
            "Protection from sorceries",
        ),
        (
            protection!(Protection::EVERYTHING),
            "Protection from everything",
        ),
        (
            protection!(Protection::MONOCOLORED),
            "Protection from monocolored",
        ),
        (
            protection!(Protection::MULTICOLORED),
            "Protection from multicolored",
        ),
        (
            protection!(Protection::From(&mana_value_at_least(3))),
            "Protection from mana value 3 or greater",
        ),
        (
            protection!(Protection::From(&Filter::Supertypes(Supertypes::SNOW))),
            "Protection from snow",
        ),
        (
            protection!(Protection::From(&Filter::Subtype(Subtype::Arcane))),
            "Protection from Arcane",
        ),
        (
            protection!(Protection::From(&Filter::Subtype(Subtype::Werewolf))),
            "Protection from Werewolves",
        ),
        (
            protection!(Protection::From(&Filter::Subtype(Subtype::Kavu))),
            "Protection from Kavu",
        ),
        (
            protection!(Protection::Colors(Colors::ALL)),
            "Protection from each color",
        ),
        (
            protection!(Protection::Colors(Colors::RED.union(Colors::WHITE))),
            "Protection from red and from white",
        ),
    ];
    for (ability, words) in &CASES {
        assert_eq!(render_ability(ability), *words);
    }
}

/// A quality that the game changes, or that the permanent's controller chose, is said in a
/// sentence and not as a keyword: Voice of All's, True-Name Nemesis's, Serra's Emissary's and
/// Empty-Shrine Kannushi's. So is an effect that doesn't remove an Aura, as Pledge of Loyalty's.
#[test]
fn protection_from_a_quality_that_changes_is_a_sentence() {
    const YOURS: Objects = permanents(Filter::Whose(&Players::You));
    static CASES: [(Ability, &str); 5] = [
        (
            Ability::static_ability(&given(
                this(),
                &[Modification::AddProtection(Protection::ChosenColor)],
            )),
            "has protection from the chosen color",
        ),
        (
            Ability::static_ability(&given(
                this(),
                &[Modification::AddProtection(Protection::CHOSEN_PLAYER)],
            )),
            "has protection from the chosen player",
        ),
        (
            Ability::static_ability(&given(
                this(),
                &[Modification::AddProtection(Protection::From(
                    &Filter::Chosen(ChosenKind::CardType),
                ))],
            )),
            "has protection from the chosen card type",
        ),
        (
            Ability::static_ability(&given(
                this(),
                &[Modification::AddProtection(Protection::ColorsOf(&YOURS))],
            )),
            "has protection from each color among permanents you control",
        ),
        (
            Ability::static_ability(&given(
                Objects::AttachedTo,
                &[Modification::AddProtection(Protection::Sparing(
                    &Protection::ColorsOf(&YOURS),
                    SparedAuras::This,
                ))],
            )),
            "has protection from each color among permanents you control. This effect doesn't \
             remove this Aura",
        ),
    ];
    for (ability, words) in &CASES {
        let said = render_ability(ability);
        assert!(said.contains(words), "{said}");
    }
}

/// Faith's Shield: a resolving effect gives a player protection, alone or with their permanents.
#[test]
fn a_player_gains_protection_from_a_chosen_color() {
    static GAIN: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::PlayerProtection(Protection::ChosenColor),
        when: When::AsUsual,
    };
    static ALONE: Effect = change_rule(&GAIN, Duration::EndOfTurn);
    static TOGETHER: Effect = sequence(&[
        change_rule(&GAIN, Duration::EndOfTurn),
        modify(
            permanents(Filter::Whose(&Players::You)),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&ALONE)),
        "You gain protection from the color of your choice until end of turn."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&TOGETHER)),
        "You and each permanent you control gain protection from the color of your choice until \
         end of turn."
    );
}

/// Immerwolf: a rule about the permanents a filter accepts.
#[test]
fn permanents_a_filter_accepts_cant_transform() {
    static STAYS: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::Transform(permanents(Filter::All(&[
            Filter::Not(&Filter::Subtype(Subtype::Human)),
            Filter::Subtype(Subtype::Werewolf),
            Filter::Whose(&Players::You),
        ]))),
        when: When::Never,
    };
    assert_eq!(
        render_ability(&Ability::rule_change(&STAYS)),
        "Non-Human Werewolves you control can't transform."
    );
}

#[test]
fn five_color_protections_group_as_each_color_but_four_do_not() {
    static FIVE: Effect = modify(
        this(),
        &[
            Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            Modification::AddProtection(Protection::Colors(Colors::BLUE)),
            Modification::AddProtection(Protection::Colors(Colors::BLACK)),
            Modification::AddProtection(Protection::Colors(Colors::RED)),
            Modification::AddProtection(Protection::Colors(Colors::GREEN)),
        ],
        Duration::UntilYourNextTurn,
    );
    static FOUR: Effect = modify(
        this(),
        &[
            Modification::AddProtection(Protection::Colors(Colors::WHITE)),
            Modification::AddProtection(Protection::Colors(Colors::BLUE)),
            Modification::AddProtection(Protection::Colors(Colors::BLACK)),
            Modification::AddProtection(Protection::Colors(Colors::RED)),
        ],
        Duration::UntilYourNextTurn,
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&FIVE)),
        "This spell gains protection from each color until your next turn."
    );
    let four = render_ability(&Ability::spell().effect(&FOUR));
    assert!(!four.contains("each color"), "{four}");
    assert!(four.contains("protection from white"), "{four}");
    assert!(four.contains("protection from red"), "{four}");
}
