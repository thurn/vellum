//! Mana in words: costs as symbols, the symbols themselves, and the mana an ability makes.

use super::{list, number};
use crate::mana::{HybridCounts as _, ManaColor, ManaCost, ManaSet, SymbolCount};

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
pub(in crate::render) fn symbol(color: ManaColor) -> &'static str {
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
pub(in crate::render) fn spent_groups(amount: crate::Amount) -> Option<(u8, String)> {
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
pub(in crate::render) fn mana_set(mana: ManaSet) -> String {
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
