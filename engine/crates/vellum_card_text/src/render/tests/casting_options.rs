//! The keyword lines of the casting options whose mechanisms are declared but not yet built:
//! madness, blitz, emerge, bestow, disturb, retrace, bargain, casualty, buyback,
//! entwine, multikicker and aftermath, each in its Oracle form.
//!
//! The definition check refuses a card with one of them until its mechanism is built, so
//! each is rendered on a card made without the check, which the test also shows refusing it.

use crate::Types;
use crate::cost::{CastingOption, CostKeyword, CostPart};
use crate::definition::{CardDef, Face, FaceIx, Shape};
use crate::filter::Filter;
use crate::mana::mana;
use crate::render::render_casting_option;

/// Each option, with the types of the face it is printed on and its line, as printed on Fiery
/// Temper, Tenacious Underdog, Elder Deep-Fiend, Crabomination, Nyxborn
/// Courser, Beloved Beggar, Raven's Crime, Torch the Tower, Make Disappear, Capsize, Tooth
/// and Nail, Everflowing Chalice and Spring // Mind.
static LINES: [(Types, CastingOption, &str); 29] = [
    (
        Types::INSTANT,
        CastingOption::Madness(mana("{R}")),
        "Madness {R} (If you discard this card, discard it into exile. When you do, cast it for \
         its madness cost or put it into your graveyard.)",
    ),
    (
        Types::CREATURE,
        CastingOption::Blitz {
            cost: mana("{2}{B}{B}"),
            parts: &[CostPart::Life(2)],
        },
        "Blitz\u{2014}{2}{B}{B}, Pay 2 life. (If you cast this spell for its blitz cost, it gains \
         haste and \"When this creature dies, draw a card.\" Sacrifice it at the beginning of \
         the next end step.)",
    ),
    (
        Types::CREATURE,
        CastingOption::emerge(
            mana("{5}{U}{U}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ),
        "Emerge {5}{U}{U}",
    ),
    (
        Types::CREATURE,
        CastingOption::emerge(
            mana("{5}{B}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ),
        "Emerge from artifact {5}{B}{B}",
    ),
    (
        Types::CREATURE,
        CastingOption::offering(&[CostPart::sacrifice(Filter::Subtype(crate::Subtype::Goblin))]),
        "Goblin offering",
    ),
    (
        Types::CREATURE,
        CastingOption::bestow(mana("{1}{G}")),
        "Bestow {1}{G}",
    ),
    (
        Types::CREATURE,
        CastingOption::Bestow {
            cost: mana("{R}"),
            parts: &[CostPart::collect_evidence(6)],
        },
        "Bestow\u{2014}{R}, Collect evidence 6.",
    ),
    (
        Types::CREATURE,
        CastingOption::Disturb(mana("{1}{W}")),
        "Disturb {1}{W}",
    ),
    (Types::SORCERY, CastingOption::Retrace, "Retrace"),
    (Types::SORCERY, CastingOption::Bargain, "Bargain"),
    (Types::INSTANT, CastingOption::Teamwork(3), "Teamwork 3"),
    (
        Types::SORCERY,
        CastingOption::TeamworkFlash(2),
        "Teamwork 2\nYou may cast this spell as though it had flash if it's cast using teamwork.",
    ),
    (Types::INSTANT, CastingOption::Casualty(1), "Casualty 1"),
    (
        Types::INSTANT,
        CastingOption::Buyback(mana("{3}")),
        "Buyback {3}",
    ),
    (
        Types::SORCERY,
        CastingOption::Entwine {
            cost: mana("{2}"),
            parts: &[],
        },
        "Entwine {2}",
    ),
    (
        Types::ARTIFACT,
        CastingOption::Multikicker(mana("{2}")),
        "Multikicker {2}",
    ),
    (Types::SORCERY, CastingOption::Aftermath, "Aftermath"),
    (
        Types::SORCERY,
        CastingOption::keyed(CostKeyword::Spectacle, mana("{R}")),
        "Spectacle {R} (You may cast this spell for its spectacle cost rather than its mana \
         cost if an opponent lost life this turn.)",
    ),
    (
        Types::SORCERY,
        CastingOption::keyed(CostKeyword::Surge, mana("{3}{U}{U}")),
        "Surge {3}{U}{U} (You may cast this spell for its surge cost if you or a teammate has \
         cast another spell this turn.)",
    ),
    (
        Types::CREATURE,
        CastingOption::keyed(CostKeyword::WebSlinging, mana("{W}")),
        "Web-slinging {W} (You may cast this spell for {W} if you also return a tapped \
         creature you control to its owner's hand.)",
    ),
    (
        Types::INSTANT,
        CastingOption::keyed(CostKeyword::Sneak, mana("{1}{W}")),
        "Sneak {1}{W} (You may cast this spell for {1}{W} if you also return an unblocked \
         attacker you control to hand during the declare blockers step.)",
    ),
    (
        Types::INSTANT,
        CastingOption::keyed(CostKeyword::JumpStart, crate::mana::ManaCost::NONE),
        "Jump-start (You may cast this card from your graveyard by discarding a card in \
         addition to paying its other costs. Then exile this card.)",
    ),
    (
        Types::SORCERY,
        CastingOption::beam_me_up(mana("{2}{U}")),
        "Beam me up {2}{U} (You may cast this card from your graveyard for {2}{U} if you also \
         return a creature you control to its owner's hand. Then exile this spell.)",
    ),
    (
        Types::CREATURE,
        CastingOption::keyed(CostKeyword::Mayhem, mana("{2}{R}")),
        "Mayhem {2}{R} (You may cast this card from your graveyard for {2}{R} if you discarded \
         it this turn. Timing rules still apply.)",
    ),
    (
        Types::SORCERY,
        CastingOption::keyed(CostKeyword::Freerunning, mana("{1}{U}")),
        "Freerunning {1}{U} (You may cast this spell for its freerunning cost if you dealt \
         combat damage to a player this turn with an Assassin or commander.)",
    ),
    (
        Types::INSTANT,
        CastingOption::keyed_parts(
            CostKeyword::Freerunning,
            &[CostPart::return_to_hand(Filter::All(&[
                Filter::Colors(crate::Colors::BLUE),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&crate::Players::You),
            ]))],
        ),
        "Freerunning\u{2014}Return a blue creature you control to its owner's hand. (You may cast \
         this spell for its freerunning cost if you dealt combat damage to a player this turn \
         with an Assassin or commander.)",
    ),
    (
        Types::SORCERY,
        CastingOption::harmonize(mana("{5}{G}{U}{R}")),
        "Harmonize {5}{G}{U}{R} (You may cast this card from your graveyard for its harmonize \
         cost. You may tap a creature you control to reduce that cost by {X}, where X is its \
         power. Then exile this spell.)",
    ),
    (
        Types::INSTANT,
        CastingOption::cleave(mana("{5}{W}"), 1),
        "Cleave {5}{W} (You may cast this spell for its cleave cost. If you do, remove the \
         words in square brackets.)",
    ),
    (
        Types::SORCERY,
        CastingOption::overload(mana("{2}{W}{W}"), 1),
        "Overload {2}{W}{W}",
    ),
];

/// A one-face card that prints `option`, made without the definition check.
fn unchecked(types: Types, option: &'static CastingOption) -> CardDef {
    let faces: &'static [Face] = Box::leak(Box::new([Face::EMPTY
        .types(types)
        .casting(std::slice::from_ref(option))]));
    CardDef {
        name: "Test Option",
        shape: Shape::Single,
        faces,
        tokens: &[],
    }
}

#[test]
fn every_declared_option_renders_its_oracle_keyword_line() {
    for (types, option, line) in &LINES {
        let def = unchecked(*types, option);
        assert_eq!(
            render_casting_option(&def, FaceIx::FRONT, *option).as_deref(),
            Some(*line),
            "{option:?}"
        );
    }
}

/// Prowl's reminder text names the creature types that its own card prints.
#[test]
fn prowl_names_the_creature_types_of_its_card() {
    use crate::Subtype::{Elf, Faerie, Goblin, Rogue};
    const PROWL: CastingOption = CastingOption::keyed(CostKeyword::Prowl, mana("{2}{U}"));
    let printed: [(&[crate::Subtype], &str); 4] = [
        (&[Goblin, Rogue], "a Goblin or Rogue"),
        (&[Faerie, Rogue], "a Faerie or Rogue"),
        (&[Elf, Rogue], "an Elf or Rogue"),
        (&[Rogue], "a Rogue"),
    ];
    for (subtypes, named) in printed {
        let mut def = unchecked(Types::CREATURE, &PROWL);
        def.faces = vec![def.faces[0].subtypes(crate::Subtypes::of(subtypes))].leak();
        assert_eq!(
            render_casting_option(&def, FaceIx::FRONT, PROWL),
            Some(format!(
                "Prowl {{2}}{{U}} (You may cast this for its prowl cost if you dealt combat damage \
                 to a player this turn with {named}.)"
            ))
        );
    }
}

/// An alternative cost that gives an opponent life uses "have an opponent gain N life" after
/// "you may", while a splice cost using the same part keeps "An opponent gains N life."
#[test]
fn opponent_gains_life_renders_with_have_in_alternative_cost_and_plain_in_splice() {
    use super::render;
    use crate::ability::Ability;
    use crate::cost::Cost;
    use crate::effect::build::{exists, permanents};
    use crate::words::SubtypeWord;
    use crate::{ManaCost, Objects, Players, Subtype};

    const FOREST: Objects = permanents(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Subtype(Subtype::Forest),
    ]));
    const ALT: CastingOption = CastingOption::alternative_if(
        &exists(&FOREST),
        ManaCost::NONE,
        &[CostPart::OpponentGainsLife(3)],
    );
    const ARCANE: Filter = Filter::SubtypeWord(SubtypeWord::new(Subtype::Arcane));
    let alt_def = unchecked(Types::INSTANT, &ALT);
    let alt_text = render(&alt_def);
    assert!(
        alt_text.contains(
            "you may have an opponent gain 3 life rather than pay this spell's mana cost."
        ),
        "got: {alt_text}"
    );

    let splice_abilities: &'static [Ability] = Box::leak(Box::new([Ability::splice_onto_cost(
        &ARCANE,
        Cost::of_parts(&[CostPart::OpponentGainsLife(5)]),
    )]));
    let splice_def = CardDef {
        name: "Test Splice",
        shape: Shape::Single,
        faces: Box::leak(Box::new([Face::EMPTY
            .types(Types::INSTANT)
            .abilities(splice_abilities)])),
        tokens: &[],
    };
    let splice_text = render(&splice_def);
    assert!(
        splice_text.contains("Splice onto Arcane\u{2014}An opponent gains 5 life."),
        "got: {splice_text}"
    );
}
