//! The English the templates share: numbers, articles, lists, mana symbols and the names of
//! characteristics.

use crate::characteristics::{Colors, Keywords, Supertypes, Types};
use crate::continuous::Governed;
use crate::effect::{Comparison, Players};
use crate::ids::{TurnPhase, TurnStep, Zone};
use crate::mana::{HybridCounts as _, SymbolCount};
use crate::mana::{ManaColor, ManaCost, ManaSet};
pub(crate) use crate::naming::{colors, hexproof_from, list, mana_color, named};
use crate::trigger::Trigger;

/// "Spend only black mana on X." It follows an ability's effect, leaving the mana symbols before the
/// colon intact, and is a paragraph of its own above a spell's effect.
pub(super) fn x_spending_restriction(color: ManaColor) -> String {
    format!("Spend only {} mana on X.", mana_color(color))
}

/// "Spend only black and/or red mana on X.": [`x_spending_restriction`] of two colors.
pub(super) fn x_spending_colors(colors: crate::Colors) -> String {
    let names: Vec<&str> = (ManaColor::ALL.into_iter().take(5))
        .filter(|color| colors.0 & (1 << color.index()) != 0)
        .map(mana_color)
        .collect();
    format!("Spend only {} mana on X.", names.join(" and/or "))
}

/// The name of a zone each player has one of: "library", "hand"
/// ([CR 400.1](https://yawgatog.com/resources/magic-rules/#R4001)).
pub(super) fn zone_name(zone: Zone) -> &'static str {
    match zone {
        Zone::Library => "library",
        Zone::Hand => "hand",
        // A card of a merged permanent is on the battlefield as part of it.
        Zone::Battlefield | Zone::Merged => "battlefield",
        Zone::Graveyard => "graveyard",
        Zone::Exile => "exile",
        Zone::Stack => "stack",
        Zone::Nowhere => "nowhere",
        Zone::Command => "command zone",
        Zone::Ante => "ante",
        Zone::Outside => "outside the game",
    }
}

/// A number of things as Oracle text spells it: "a card", "two cards", up to ten, then
/// digits ("11 cards").
pub(super) fn number(n: u8) -> String {
    const WORDS: [&str; 21] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    WORDS
        .get(usize::from(n))
        .map_or_else(|| n.to_string(), |word| (*word).to_owned())
}

/// "Second", "third": a position counted from the top of a library
/// ([CR 401.7](https://yawgatog.com/resources/magic-rules/#R4017)): "If an effect causes a
/// player to put a card into a library 'Nth from the top,' ...".
pub(super) fn ordinal(n: u8) -> String {
    const WORDS: [&str; 13] = [
        "zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
        "ninth", "tenth", "eleventh", "twelfth",
    ];
    WORDS
        .get(usize::from(n))
        .map_or_else(|| format!("{n}th"), |word| (*word).to_owned())
}

/// "a" or "an", by the sound of the word that follows: "an artifact", "a +1/+1 counter", and
/// for a number, its spoken name: "an 8/8", "an 11/11", "a 1/1".
pub(super) fn article(word: &str) -> &'static str {
    let digits = word.len() - word.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let number = &word[..digits];
    match word.chars().next() {
        // "A unity counter": it starts with the sound of "you".
        _ if word.starts_with("unity") => "a",
        // "An hour counter": its first letter is silent.
        _ if word.starts_with("hour") => "an",
        Some(c) if "aeiouAEIOU".contains(c) => "an",
        // "eight", "eighty", "eight hundred", "eleven" and "eighteen".
        Some('8') => "an",
        _ if number == "11" || number == "18" => "an",
        _ => "a",
    }
}

/// `word` with its article: "an Island".
pub fn with_article(word: &str) -> String {
    format!("{} {word}", article(word))
}

/// `count` things: "a card", "two cards", "X cards".
pub(super) fn counted(count: u8, singular: &str, plural: &str) -> String {
    // The most a count holds stands for "any number", as a search for any number of cards.
    if count == u8::MAX {
        format!("any number of {plural}")
    } else if count == 1 {
        with_article(singular)
    } else {
        format!("{} {plural}", number(count))
    }
}

/// The plural of a noun Oracle text uses: "creatures", "sorceries", "Equipment".
pub(super) fn plural(noun: &str) -> String {
    // A subtype is capitalized; the few that do not take an "s" are the ones the pool names.
    // "Plains" is its own plural, as Oracle text writes "control no Plains".
    if matches!(
        noun,
        "Equipment"
            | "Fish"
            | "Sheep"
            | "Elk"
            | "Plains"
            | "Eldrazi"
            | "Merfolk"
            | "Kavu"
            | "Spacecraft"
    ) {
        return noun.to_owned();
    }
    // "Mice" and "Heroes": the creature types whose plurals follow no rule here.
    match noun {
        "Mouse" => return "Mice".to_owned(),
        "Hero" => return "Heroes".to_owned(),
        "Ox" => return "Oxen".to_owned(),
        "Zubera" => return "Zubera".to_owned(),
        "Fungus" => return "Fungi".to_owned(),
        "Pegasus" => return "Pegasi".to_owned(),
        _ => {}
    }
    // "Elves", "Dwarves", "Wolves": the creature types whose "f" becomes "ves".
    if matches!(noun, "Elf" | "Dwarf" | "Wolf" | "Werewolf") {
        return format!("{}ves", &noun[..noun.len() - 1]);
    }
    // "Sorceries", "libraries", "Allies": a "y" after a consonant becomes "ies".
    if let Some(stem) = noun.strip_suffix('y')
        && stem.ends_with(|c: char| c.is_ascii_alphabetic() && !"aeiouAEIOU".contains(c))
    {
        return format!("{stem}ies");
    }
    if noun.ends_with(['s', 'x']) || noun.ends_with("ch") || noun.ends_with("sh") {
        return format!("{noun}es");
    }
    format!("{noun}s")
}

/// `text` with its first letter capitalized, as a sentence starts.
pub(super) fn capitalized(text: &str) -> String {
    // A mark on the first words stays before them.
    if let Some(mark) = text.chars().next().filter(|&c| super::named::is_mark(c)) {
        return format!("{mark}{}", capitalized(&text[mark.len_utf8()..]));
    }
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// `text` with its first letter in lower case, as a clause inside a sentence starts. A word
/// that starts with two capitals ("X") or a symbol is left as it is.
pub(super) fn uncapitalized(text: &str) -> String {
    // A subtype keeps its capital: "Birds you control".
    let word = text.split([' ', ',']).next().unwrap_or_default();
    if crate::characteristics::Subtype::ALL
        .iter()
        .any(|subtype| word == subtype.name() || word == plural(subtype.name()))
    {
        return text.to_owned();
    }
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(first), Some(second)) if first.is_uppercase() && second.is_lowercase() => first
            .to_lowercase()
            .chain(Some(second))
            .chain(chars)
            .collect(),
        _ => text.to_owned(),
    }
}

/// Capitalizes `text` and adds a full stop if its text or reminder lacks one.
pub(super) fn sentence(text: &str) -> String {
    let text = capitalized(text.trim());
    if text.is_empty()
        || text.ends_with('.')
        || text.ends_with('"')
        || text.ends_with(".)")
        || text.ends_with(".\")")
    {
        text
    } else {
        format!("{text}.")
    }
}

/// A mana cost in braces, X first, as Oracle text writes it: "{X}{2}{W}{W}", "{1}{W/B}{W/B}"
/// ([CR 107.4](https://yawgatog.com/resources/magic-rules/#R1074)): "The mana symbols are
/// {W}, {U}, {B}, {R}, {G}, and {C}; the numerical symbols {0}, {1}, {2}, {3}, {4}, and so
/// on; the variable symbol {X}; the hybrid symbols {W/U}, {W/B}, {U/B}, {U/R}, {B/R}, {B/G},
/// {R/G}, {R/W}, {G/W}, and {G/U}; ...". A cost of nothing is "{0}". Hybrid symbols come
/// before the other colored symbols, as most printed costs that have both write them
/// ("{2}{W/B}{U}"). The Phyrexian symbols, such as {B/P} (see CR 107.4f), come after the
/// ordinary symbols of their color ("{2}{U}{U/P}"). Monocolored hybrid symbols follow the
/// generic mana, in color order ("{2/W}{2/B}{2/R}").
/// Two and three colors come in the order printed costs use ([`printed_order`]).
pub fn mana_text(cost: ManaCost<impl Into<u64>, impl SymbolCount>) -> String {
    let cost = cost.map_generic(Into::into);
    let order = printed_order(&cost);
    mana_text_in_order(cost, order)
}

/// A two-color cost's colors in the same order as the corresponding hybrid symbol, and a
/// three-color cost's in the order printed costs use: three neighbours on the color wheel from
/// the first of them ("{G}{W}{U}"), and three with a gap between each from the one two steps
/// before the next ("{G}{U}{R}", Mammoth Bellow's harmonize cost).
fn printed_order<S: SymbolCount>(cost: &ManaCost<u64, S>) -> [ManaColor; 6] {
    use ManaColor::{Blue, Green, Red, White};

    let mut order = ManaColor::ALL;
    let present = |i: usize| cost.symbols[ManaColor::ALL[i % 5].index()] != S::NO_SYMBOLS;
    let count = (0..5).filter(|&i| present(i)).count();
    if count == 3 {
        let step = if (0..5).any(|i| present(i) && present(i + 1) && present(i + 2)) {
            1
        } else {
            2
        };
        let first = (0..5)
            .find(|&i| present(i) && present(i + step) && present(i + 2 * step))
            .expect("three colors are neighbours or a step of two apart");
        for (k, slot) in order[..5].iter_mut().enumerate() {
            *slot = ManaColor::ALL[(first + k * step) % 5];
        }
        // The two colors left out follow, unprinted: they have no symbols.
    } else if count == 2 {
        // These pairs run opposite to WUBRG order (CR 107.4).
        for (first, second) in [(Red, White), (Green, White), (Green, Blue)] {
            if present(first.index()) && present(second.index()) {
                order.swap(first.index(), second.index());
                break;
            }
        }
    }
    // Colorless is printed before the colors.
    order.rotate_right(1);
    order
}

fn mana_text_in_order<S: SymbolCount>(
    mut cost: ManaCost<u64, S>,
    colors: [ManaColor; 6],
) -> String {
    // A payment under way may have paid half of a symbol, which is written as generic mana.
    let (monocolored, generic) = cost.hybrid.monocolored().as_written();
    cost.generic += u64::from(generic);
    let mut text = "{X}".repeat(usize::from(cost.x));
    if cost.generic > 0
        || (cost.x == 0 && cost.symbols == [S::NO_SYMBOLS; 6] && cost.hybrid.total() == 0)
    {
        text.push('{');
        text.push_str(&cost.generic.to_string());
        text.push('}');
    }
    for (color, count) in ManaColor::ALL.into_iter().zip(monocolored) {
        let letter = &symbol(color)[1..2];
        text.push_str(&format!("{{2/{letter}}}").repeat(usize::from(count)));
    }
    // A hybrid Phyrexian symbol stands between the ordinary symbols of its two colors, as in
    // "{2}{R}{R/G/P}{G}".
    let hybrid_phyrexian = (cost.hybrid.phyrexian_pair())
        .map(|pair| hybrid_symbol(crate::Hybrid::PAIRS[usize::from(pair)]));
    for (colors, count) in cost.hybrid.pairs().filter(|_| hybrid_phyrexian.is_none()) {
        text.push_str(
            &hybrid_symbol(colors).repeat(usize::try_from(count).expect("symbol count fits usize")),
        );
    }
    let phyrexian = cost.phyrexian_color();
    for color in colors {
        let mut n = cost.symbols[color.index()].into();
        if phyrexian == Some(color.index()) {
            n -= u64::from(cost.phyrexian());
        }
        // A symbol such as {C/W} is counted among those of its color.
        let colorless = n.min(cost.hybrid.colorless_hybrid(color.index()).into());
        n -= colorless;
        text.push_str(&symbol(color).repeat(usize::try_from(n).expect("symbol count fits usize")));
        if colorless > 0 {
            let letter = &symbol(color)[1..2];
            let count = usize::try_from(colorless).expect("symbol count fits usize");
            text.push_str(&format!("{{C/{letter}}}").repeat(count));
        }
        if phyrexian == Some(color.index()) {
            let letter = &symbol(color)[1..2];
            text.push_str(&format!("{{{letter}/P}}").repeat(usize::from(cost.phyrexian())));
        }
        if let Some(pair) = hybrid_phyrexian
            && pair[1..2] == symbol(color)[1..2]
        {
            text.push_str(&pair.replace('}', "/P}"));
        }
    }
    // A snow symbol is printed last, as in "{1}{S}" and "{2}{G}{S}".
    text.push_str(&"{S}".repeat(cost.snow().into()));
    text
}

/// The symbol of a two-color hybrid pair of [`crate::Hybrid::PAIRS`], such as "{W/B}", its
/// halves in the order CR 107.4 lists the symbol.
///
/// # Panics
///
/// On a set of colors that is no pair.
fn hybrid_symbol(colors: u8) -> &'static str {
    const SYMBOLS: [&str; 10] = [
        "{W/U}", "{U/B}", "{B/R}", "{R/G}", "{G/W}", "{W/B}", "{U/R}", "{B/G}", "{R/W}", "{G/U}",
    ];
    SYMBOLS[crate::Hybrid::pair(colors).expect("a hybrid pair")]
}

/// The symbol of one mana of a color, or of colorless mana: "{U}", "{C}" (CR 107.4).
pub(super) fn symbol(color: ManaColor) -> &'static str {
    match color {
        ManaColor::White => "{W}",
        ManaColor::Blue => "{U}",
        ManaColor::Black => "{B}",
        ManaColor::Red => "{R}",
        ManaColor::Green => "{G}",
        ManaColor::Colorless => "{C}",
    }
}

/// "For each {U}{U}" counts pairs of one color ([`crate::Amount::DividedBy`] of
/// [`crate::PaidAmount::ColorSpent`]), and "three ... for each" times them: how many a pair is worth
/// and the symbols of one pair. `None` for any other amount.
pub(super) fn spent_groups(amount: crate::Amount) -> Option<(u8, String)> {
    use crate::{Amount, PaidAmount};
    let (times, amount) = match amount {
        Amount::Times(n, amount) => (n, *amount),
        other => (1, other),
    };
    let Amount::DividedBy {
        of: &Amount::Paid(PaidAmount::ColorSpent(_, color)),
        by,
    } = amount
    else {
        return None;
    };
    Some((times, symbol(color).repeat(by.into())))
}

/// What "add [mana]" adds, such as "{U}", "{C}{C}", "{W} or {U}", "{G}, {W}, or {U}", and
/// "one mana of any color" for all five colors. Where the set has several kinds, the player
/// chooses one ([CR 106.3](https://yawgatog.com/resources/magic-rules/#R1063)).
pub(super) fn mana_set(mana: ManaSet) -> String {
    let colors: Vec<ManaColor> = ManaColor::ALL
        .into_iter()
        .filter(|&color| mana.includes(color))
        .collect();
    let five = ManaColor::ALL
        .iter()
        .filter(|&&color| color != ManaColor::Colorless)
        .all(|&color| mana.includes(color));
    if five {
        return if mana.amount == 1 {
            "one mana of any color".to_owned()
        } else {
            format!("{} mana of any one color", number(mana.amount))
        };
    }
    let each: Vec<String> = colors
        .iter()
        .map(|&color| symbol(color).repeat(usize::from(mana.amount)))
        .collect();
    list(&each, "or")
}

/// The card types of a set, in lower case: "artifact", "creature"
/// ([CR 205.2a](https://yawgatog.com/resources/magic-rules/#R2052a)).
pub(super) fn types(types: Types) -> Vec<String> {
    named(types, Types::NAMED, Types::contains)
}

/// The card types of a token in the order a type line says them: "enchantment creature",
/// "land creature" ([CR 205.1](https://yawgatog.com/resources/magic-rules/#R2051)).
pub(super) fn type_line(set: Types) -> String {
    let mut said = types(set);
    said.sort_by_key(|word| {
        ["enchantment", "artifact", "land", "creature"]
            .iter()
            .position(|&each| each == word)
    });
    said.join(" ")
}

/// The supertypes of a set, in lower case: "basic", "legendary"
/// ([CR 205.4a](https://yawgatog.com/resources/magic-rules/#R2054a)).
pub(super) fn supertypes(supertypes: Supertypes) -> Vec<String> {
    named(supertypes, Supertypes::NAMED, Supertypes::contains)
}

/// The colors of a token, as Oracle text orders them: a pair whose colors are not neighbors
/// in the order white, blue, black, red, green is said the other way round, as its mana
/// symbols are ([`mana_text`]): "green and white", "red and white", "green and
/// blue".
pub(super) fn colors_in_pair_order(set: Colors) -> Vec<String> {
    let mut named = colors(set);
    if [
        Colors::RED.union(Colors::WHITE),
        Colors::GREEN.union(Colors::WHITE),
        Colors::GREEN.union(Colors::BLUE),
    ]
    .contains(&set)
    {
        named.reverse();
    }
    named
}

/// What an object that becomes exactly these colors is: "white", "blue and red", or
/// "colorless" with none ([CR 105.2c](https://yawgatog.com/resources/magic-rules/#R1052c)):
/// "A colorless object has no color."
pub(super) fn color_words(set: Colors) -> String {
    if set == Colors::NONE {
        "colorless".to_owned()
    } else if set == Colors::ALL {
        "all colors".to_owned()
    } else {
        list(&colors_in_pair_order(set), "and")
    }
}

/// The keyword abilities of a set, in lower case, flash first and flying next, as Oracle
/// text tends to print them: "flash", "flying", "first strike"
/// ([CR 702.1](https://yawgatog.com/resources/magic-rules/#R7021)).
pub(super) fn keywords(keywords: Keywords) -> Vec<String> {
    let hexproof = keywords.hexproof_colors();
    // The name of this constant leaves out what Oracle text says of the abilities.
    let from_abilities = keywords.contains(Keywords::HEXPROOF_FROM_ABILITIES);
    // "Hexproof from artifacts, creatures, and enchantments" says "hexproof from" once.
    let by_type: Vec<&str> = [
        (Keywords::HEXPROOF_FROM_ARTIFACTS, "artifacts"),
        (Keywords::HEXPROOF_FROM_CREATURES, "creatures"),
        (Keywords::HEXPROOF_FROM_ENCHANTMENTS, "enchantments"),
    ]
    .into_iter()
    .filter(|&(keyword, _)| keywords.contains(keyword))
    .map(|(_, name)| name)
    .collect();
    let mut names = named(
        keywords
            .minus(Keywords::hexproof_from(hexproof))
            .minus(Keywords::HEXPROOF_FROM_ABILITIES)
            .minus(Keywords::HEXPROOF_FROM_ARTIFACTS)
            .minus(Keywords::HEXPROOF_FROM_CREATURES)
            .minus(Keywords::HEXPROOF_FROM_ENCHANTMENTS),
        Keywords::NAMED,
        Keywords::contains,
    );
    if !hexproof.is_empty() {
        names.push(hexproof_from(hexproof));
    }
    if from_abilities {
        names.push("hexproof from activated and triggered abilities".to_owned());
    }
    if !by_type.is_empty() {
        let by_type: Vec<String> = by_type.into_iter().map(str::to_owned).collect();
        names.push(format!("hexproof from {}", list(&by_type, "and")));
    }
    // Oracle text lists indestructible after the other keywords: "hexproof and
    // indestructible", "deathtouch and indestructible".
    let rank = |name: &String| match name.as_str() {
        "flash" => 0,
        "flying" => 1,
        "indestructible" => 3,
        _ => 2,
    };
    names.sort_by_key(rank);
    // "Trample and haste", "hexproof and menace", "deathtouch and lifelink".
    for (first, second) in [
        ("trample", "haste"),
        ("hexproof", "menace"),
        ("deathtouch", "lifelink"),
    ] {
        if names == [second, first] {
            names.swap(0, 1);
        }
    }
    names
}

/// The name of a keyword an effect offers as a choice, as a button says it: "Double strike".
pub fn render_keyword(keyword: Keywords) -> String {
    (keywords(keyword).first()).map_or_default(|name| capitalized(name))
}

/// The name of a choice offered by [`crate::Effect::ModifyByChoice`]: a keyword or a protection
/// quality, capitalized for a button ("Double strike", "Protection from red").
pub fn render_by_choice_option(choice: &crate::Modification) -> String {
    match choice {
        crate::Modification::AddKeywords(set) => render_keyword(*set),
        crate::Modification::AddProtection(from) => {
            let mut ctx = super::Ctx::of_face(&crate::Face::EMPTY, "");
            capitalized(&ctx.protection(*from, super::protection::SaidBy::Resolving))
        }
        _ => String::new(),
    }
}

/// The names of the keywords in `flags`, each capitalized, in Oracle order: `["Trample"]`.
pub fn render_keywords(flags: Keywords) -> Vec<String> {
    keywords(flags)
        .into_iter()
        .map(|name| capitalized(&name))
        .collect()
}

/// A power or toughness change as Oracle prints it, a zero taking the other number's sign:
/// "+1/+1", "-2/-0" ([CR 613.4c](https://yawgatog.com/resources/magic-rules/#R6134c)).
pub(super) fn pt_change(power: impl Into<i16>, toughness: impl Into<i16>) -> String {
    let (power, toughness) = (power.into(), toughness.into());
    let sign = |n: i16, other: i16| {
        if n > 0 || (n == 0 && other >= 0) {
            format!("+{n}")
        } else {
            format!("-{}", n.unsigned_abs())
        }
    };
    format!("{}/{}", sign(power, toughness), sign(toughness, power))
}

/// The name of a step or phase as a trigger says it, such as "upkeep" or "end step"
/// ([CR 500.1](https://yawgatog.com/resources/magic-rules/#R5001)).
pub(super) fn step_name(step: TurnStep) -> &'static str {
    match step {
        TurnStep::Untap => "untap step",
        TurnStep::Upkeep => "upkeep",
        TurnStep::Draw => "draw step",
        TurnStep::PrecombatMain => "first main phase",
        TurnStep::BeginningOfCombat => "combat",
        TurnStep::DeclareAttackers => "declare attackers step",
        TurnStep::DeclareBlockers => "declare blockers step",
        TurnStep::FirstStrikeDamage => "first-strike damage step",
        TurnStep::CombatDamage => "combat damage step",
        TurnStep::EndOfCombat => "end of combat step",
        TurnStep::PostcombatMain => "postcombat main phase",
        TurnStep::End => "end step",
        TurnStep::Cleanup => "cleanup step",
    }
}

/// "At the beginning of combat" on your turn, on each opponent's turn or on every turn
/// ([CR 507.1](https://yawgatog.com/resources/magic-rules/#R5071)), for an ability that is not
/// delayed and names no particular turn.
pub(super) fn combat_trigger(trigger: &Trigger) -> Option<&'static str> {
    if trigger.delayed || trigger.next_turn || trigger.exact_turn {
        None
    } else if trigger.whose == Players::You {
        Some("at the beginning of combat on your turn")
    } else if trigger.whose == Players::EachPlayer {
        Some("at the beginning of each combat")
    } else if trigger.whose == Players::EachOpponent {
        Some("at the beginning of combat on each opponent's turn")
    } else {
        None
    }
}

/// A step as an instruction names it.
pub(super) fn step_noun(step: TurnStep) -> &'static str {
    match step {
        TurnStep::Upkeep => "upkeep step",
        TurnStep::BeginningOfCombat => "beginning of combat step",
        TurnStep::Untap
        | TurnStep::Draw
        | TurnStep::PrecombatMain
        | TurnStep::DeclareAttackers
        | TurnStep::DeclareBlockers
        | TurnStep::FirstStrikeDamage
        | TurnStep::CombatDamage
        | TurnStep::EndOfCombat
        | TurnStep::PostcombatMain
        | TurnStep::End
        | TurnStep::Cleanup => step_name(step),
    }
}

/// The step or the kind of phase that a rule change has players skip: "draw step", "combat phase".
///
/// # Panics
///
/// For any other rule change, which no caller gives.
pub(super) fn skipped_noun(what: Governed) -> &'static str {
    match what {
        Governed::TakeStep(step) => step_noun(step),
        Governed::TakePhase(TurnPhase::Beginning) => "beginning phase",
        Governed::TakePhase(TurnPhase::Main) => "main phase",
        Governed::TakePhase(TurnPhase::Combat) => "combat phase",
        Governed::TakePhase(TurnPhase::Ending) => "ending phase",
        _ => unreachable!("a rule change that skips part of a turn"),
    }
}

/// Whether `what` is "it", marked or not ([`super::Ctx::naming`]).
pub(super) fn is_it(what: &str) -> bool {
    what == "it" || super::named::unmarked(what) == "it"
}

/// "Is", "isn't", "are", "aren't" after `what`, with "it is" as "it's".
pub(super) fn be(what: &str, plural: bool, positive: bool) -> String {
    match (what, plural, positive) {
        (it, _, true) if is_it(it) => format!("{it}'s"),
        (it, _, false) if is_it(it) => format!("{it} isn't"),
        (_, true, true) => format!("{what} are"),
        (_, true, false) => format!("{what} aren't"),
        (_, false, true) => format!("{what} is"),
        (_, false, false) => format!("{what} isn't"),
    }
}

/// "Was" or "were" after `what`.
pub(super) fn was(what: &str, plural: bool) -> String {
    if plural {
        format!("{what} were")
    } else {
        format!("{what} was")
    }
}

/// "You're", "you're not", "an opponent is": `who` and the verb before "the starting player".
pub(super) fn starting(who: &str, positive: bool) -> String {
    match (who, positive) {
        ("you", true) => "you're".to_owned(),
        ("you", false) => "you're not".to_owned(),
        _ => be(who, false, positive),
    }
}

/// "Five or more", "two or fewer", "exactly three", "no".
pub(super) fn how_many(comparison: Comparison, n: u8) -> String {
    let word = number(n);
    match comparison {
        Comparison::LessThan if n == 1 => "no".to_owned(),
        Comparison::AtLeast => format!("{word} or more"),
        Comparison::AtMost | Comparison::Equal if n == 0 => "no".to_owned(),
        Comparison::AtMost => format!("{word} or fewer"),
        Comparison::Equal => format!("exactly {word}"),
        Comparison::MoreThan => format!("more than {word}"),
        Comparison::LessThan => format!("fewer than {word}"),
        Comparison::Prime => "a prime number of".to_owned(),
    }
}

/// How long an effect lasts that the crown of the player it names keeps going.
pub(super) const WHILE_MONARCH: &str = "for as long as they're the monarch";

/// How long a continuous effect from a resolving spell lasts, after what it does
/// ([CR 611.2a](https://yawgatog.com/resources/magic-rules/#R6112a)): "until end of turn".
/// `this` is how the object refers to itself, for a duration bound to it.
pub(super) fn duration_suffix(duration: crate::continuous::Duration, this: &str) -> String {
    match duration {
        crate::continuous::Duration::EndOfTurn => " until end of turn".to_owned(),
        crate::continuous::Duration::UntilTurnedFaceDown => {
            format!(" until {this} is turned face down")
        }
        crate::continuous::Duration::UntilYourNextTurn => " until your next turn".to_owned(),
        crate::continuous::Duration::UntilYourNextEndStep => " until your next end step".to_owned(),
        crate::continuous::Duration::UntilYourNextUpkeep => " until your next upkeep".to_owned(),
        crate::continuous::Duration::UntilEndOfYourNextUpkeep => {
            " until the end of your next upkeep".to_owned()
        }
        crate::continuous::Duration::EndOfNextTurn => " this turn and next turn".to_owned(),
        crate::continuous::Duration::UntilTheirNextUntapStep(_) => {
            " until its controller's next untap step".to_owned()
        }
        crate::continuous::Duration::UntilNextEndStep => " until the next end step".to_owned(),
        crate::continuous::Duration::EndOfYourNextTurn => {
            " until the end of your next turn".to_owned()
        }
        crate::continuous::Duration::EndOfTheirNextTurn => {
            " until the end of their next turn".to_owned()
        }
        crate::continuous::Duration::UntilTheirNextEndStep => {
            " until that player's next end step".to_owned()
        }
        crate::continuous::Duration::UntilTheirNextTurn(_) => {
            " until that player's next turn".to_owned()
        }
        crate::continuous::Duration::ThroughNextCombat(whose) => {
            format!(" {}", through_next_combat(*whose))
        }
        crate::continuous::Duration::WhileMonarch(_) => format!(" {WHILE_MONARCH}"),
        crate::continuous::Duration::DuringTheirNextTurn => {
            " during that player's next turn".to_owned()
        }
        crate::continuous::Duration::WhileControlled => {
            " until you lose control of the spell or the permanent it becomes".to_owned()
        }
        crate::continuous::Duration::WhileAttached => " until it becomes unattached".to_owned(),
        crate::continuous::Duration::ControllersNextCombat => {
            " during its controller's next combat phase".to_owned()
        }
        crate::continuous::Duration::EndOfCombat => " until end of combat".to_owned(),
        crate::continuous::Duration::ThatCombat => " that combat".to_owned(),
        crate::continuous::Duration::UntilAnotherExiledWithThis => {
            format!(" until you exile another card with {this}")
        }
        crate::continuous::Duration::UntilThisCardCastFromExile => {
            format!(" until {this} is cast from exile")
        }
        crate::continuous::Duration::WhileSource(bound) => {
            format!(" {}", source_bound(bound, this))
        }
        crate::continuous::Duration::WhileSameController => {
            " for as long as they control it".to_owned()
        }
        crate::continuous::Duration::WhileAffectedHas(kind) => {
            format!(" {}", while_it_has(kind, "it"))
        }
        crate::continuous::Duration::WhileSourceTappedAnd(_) => {
            format!(" {}", super::while_it_has::while_tapped_and_weaker(this))
        }
        crate::continuous::Duration::WhileAffectedMatches(filter) => {
            format!(" {}", super::while_it_has::while_it_is(filter, "it"))
        }
        crate::continuous::Duration::WhileAffectedTapped => {
            " for as long as it remains tapped".to_owned()
        }
        crate::continuous::Duration::WhileAnyCarriedExiled => {
            " for as long as any of those cards remain exiled".to_owned()
        }
        crate::continuous::Duration::WhilePlayerHas(kind) => {
            format!(
                " for as long as they have {} counter",
                with_article(kind.name())
            )
        }
        crate::continuous::Duration::WhileTapped(_) => {
            " for as long as that creature remains tapped".to_owned()
        }
        crate::continuous::Duration::WhileAttachedToIt(attachment) => {
            format!(" {}", super::while_attached::kept_by(*attachment, this))
        }
        crate::continuous::Duration::UntilPlayerCasts(_)
        | crate::continuous::Duration::WhileTopOfLibrary => {
            format!(" {}", super::while_it_has::waiting_words(duration))
        }
        crate::continuous::Duration::Indefinite => String::new(),
    }
}

/// "Until end of combat on your next turn" ([`crate::Duration::ThroughNextCombat`]), or on that
/// player's.
pub(super) fn through_next_combat(whose: crate::Players) -> String {
    let whose = if whose == crate::Players::You {
        "your"
    } else {
        "that player's"
    };
    format!("until end of combat on {whose} next turn")
}

/// How long an effect lasts that the counters of what it affects, `who`, keep going: "for as
/// long as that land has a blight counter on it".
pub(super) fn while_it_has(kind: crate::CounterKind, who: &str) -> String {
    format!(
        "for as long as {who} has {} counter on it",
        with_article(kind.name())
    )
}

/// How long a duration bound to its source lasts, with `this` as the source's name for
/// itself: "for as long as this creature remains on the battlefield", "for as long as you
/// control Rubinia Soulsinger and Rubinia Soulsinger remains tapped".
pub(super) fn source_bound(bound: crate::continuous::SourceBound, this: &str) -> String {
    match (bound.you_control, bound.tapped) {
        (false, false) if bound.until_leaves => format!("until {this} leaves the battlefield"),
        (false, false) => format!("for as long as {this} remains on the battlefield"),
        (true, false) => format!("for as long as you control {this}"),
        (false, true) => format!("for as long as {this} remains tapped"),
        (true, true) => format!("for as long as you control {this} and {this} remains tapped"),
    }
}

/// "A land", "an artifact creature": what one object is.
pub(super) fn a_types(set: crate::Types) -> String {
    with_article(&types(set).join(" "))
}

/// "Lands", "artifact creatures": what several objects are.
pub(super) fn plural_types(set: crate::Types) -> String {
    plural(&types(set).join(" "))
}

/// "Its" for "it", or the phrase with "'s".
pub(super) fn possessive(who: &str) -> String {
    if who == "it" {
        "its".to_owned()
    } else if let Some(its) = super::named::marked_its(who) {
        its
    } else {
        format!("{who}'s")
    }
}

/// What a subtype is added to: "its other land types" for a land type, "its other types"
/// for any other.
pub(super) fn other_types(subtype: crate::Subtype) -> &'static str {
    if subtype.card_type() == crate::Types::LAND {
        "land types"
    } else {
        "types"
    }
}

/// Basic land types as a land becomes them: "a Mountain", or "Mountains" for several lands.
pub(super) fn land_types(set: crate::BasicLandTypes, plural: bool) -> String {
    let names: Vec<String> = set
        .subtypes()
        .map(|subtype| match (plural, subtype.name()) {
            (false, name) => with_article(name),
            (true, name) if name.ends_with('s') => name.to_owned(),
            (true, name) => format!("{name}s"),
        })
        .collect();
    list(&names, "and")
}

/// The words before what happens when `condition` doesn't hold: "otherwise, ", or the other
/// result of a coin flip, which Oracle text names: "If you lose the flip, ~ deals 1 damage to you.
/// If you win the flip, ...".
pub(super) const fn or_else(condition: crate::effect::Condition) -> &'static str {
    use crate::effect::Condition;
    match condition {
        Condition::WonFlip => "if you lose the flip, ",
        Condition::Not(Condition::WonFlip) => "if you win the flip, ",
        _ => "otherwise, ",
    }
}
