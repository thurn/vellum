use super::{Hybrid, ManaCost, mana};

#[test]
fn mana_reads_scryfall_notation() {
    const DRAIN: ManaCost = mana("{1}{U}{U}");
    assert_eq!(DRAIN, ManaCost::new(1, [0, 2, 0, 0, 0, 0]));
    assert_eq!(mana(""), ManaCost::NONE);
    assert_eq!(mana("{0}"), ManaCost::NONE);
    assert_eq!(mana("{12}"), ManaCost::generic(12));
    assert_eq!(mana("{X}"), ManaCost::X);
    assert_eq!(
        mana("{X}{X}{2}{W}{B}{R}{G}{C}"),
        ManaCost {
            generic: 2,
            symbols: [1, 0, 1, 1, 1, 1],
            x: 2,
            hybrid: Hybrid::NONE,
        }
    );
}

#[test]
fn mana_reads_hybrid_symbols() {
    let lurrus = mana("{1}{W/B}{W/B}");
    let wb = Hybrid::pair(0b00101).expect("W/B");
    assert_eq!(lurrus.hybrid.count(wb), 2);
    assert_eq!(lurrus.hybrid.total(), 2);
    assert_eq!(lurrus.mana_value(), 3);
    assert_eq!(lurrus.total(0), 3);
    assert_eq!(lurrus.color_bits(), 0b00101);
    assert_eq!(mana("{B/W}"), mana("{W/B}"));
    let leyline = mana("{G/W}{G/U}{B/G}{R/G}");
    assert_eq!(leyline.hybrid.pairs().count(), 4);
    assert_eq!(leyline.color_bits(), 0b11111);
    assert_eq!(lurrus.plus(lurrus).hybrid.count(wb), 4);
    assert_eq!(
        format!("{lurrus:?}"),
        "ManaCost { generic: 1, symbols: [0, 0, 0, 0, 0, 0], x: 0, hybrid: Hybrid { W/B: 2 } }"
    );
    assert_eq!(
        format!("{:?}", mana("{U}")),
        "ManaCost { generic: 0, symbols: [0, 1, 0, 0, 0, 0], x: 0 }"
    );
}

/// Reaper King's {2/W}{2/U}{2/B}{2/R}{2/G} has mana value 10 and is every color, and each
/// symbol counts once toward devotion to its color.
#[test]
fn mana_reads_monocolored_hybrid() {
    use super::{Monocolored, devotion_symbols};
    use crate::characteristics::Colors;
    let king = mana("{2/W}{2/U}{2/B}{2/R}{2/G}");
    assert_eq!(king.hybrid.monocolored(), Monocolored::new([1; 5]));
    assert_eq!((king.mana_value(), king.total(0)), (10, 5));
    assert_eq!(mana("{X}{2/R}{2/R}").mana_value_with_x(3), 7);
    assert_eq!(king.color_bits(), 0b11111);
    assert!(!king.is_empty() && !king.hybrid.has_pairs());
    assert_eq!(king.phyrexian(), 0);
    let processions = mana("{2/W}{2/W}{2/W}").plus(mana("{1}{2/W}{2/U}"));
    assert_eq!(processions, mana("{1}{2/W}{2/W}{2/W}{2/W}{2/U}"));
    assert_eq!(devotion_symbols(processions, Colors(0b00001)), 4);
    assert_eq!(devotion_symbols(processions, Colors(0b00011)), 5);
    assert_eq!(
        format!("{:?}", mana("{2/B}{2/G}")),
        "ManaCost { generic: 0, symbols: [0, 0, 0, 0, 0, 0], x: 0, hybrid: Hybrid { 2/B: 1, 2/G: 1 } }"
    );
}

/// A cost holds one kind of hybrid symbol, so a sum of two kinds keeps the other kind and
/// counts {2/W} as {2}.
#[test]
fn a_sum_of_two_kinds_of_hybrid_symbols_counts_monocolored_ones_as_generic() {
    assert_eq!(mana("{W/B}").plus(mana("{2/W}{2/U}")), mana("{4}{W/B}"));
    assert_eq!(mana("{2/W}").plus(mana("{1}{B/P}")), mana("{3}{B/P}"));
    assert_eq!(mana("{W/B}").plus(mana("{B/P}")), mana("{B}{W/B}"));
}

/// The printed notation of a cost and the mana that pays it in a wider layout are the same
/// symbols.
#[test]
fn a_payment_keeps_monocolored_hybrid_symbols() {
    let printed = mana("{1}{2/R}{2/W}{2/B}");
    let wide = printed.try_map_symbols::<u64>().expect("a wide payment");
    assert_eq!((wide.total(0), wide.payment_symbols()), (4, 3));
    assert_eq!(wide.prompt_cost(), printed);
}

#[test]
#[should_panic(expected = "hybrid symbols of one kind")]
fn mana_refuses_two_kinds_of_hybrid() {
    mana("{2/W}{W/U}");
}

#[test]
fn mana_reads_colorless_hybrid_beside_no_other_kind() {
    let cost = mana("{2}{W}{C/W}{C/G}");
    assert_eq!(cost.symbols, [2, 0, 0, 0, 1, 0]);
    let counts = std::array::from_fn(|color| cost.hybrid.colorless_hybrid(color));
    assert_eq!(counts, [1, 0, 0, 0, 1]);
    for refused in [
        "{C/W}{W/U}",
        "{C/W}{2/W}",
        "{C/W}{B/P}",
        "{C/W}{G/U/P}",
        "{C/W}{S}",
        "{C/C}",
        "{W/C}",
        "{C/2}",
    ] {
        assert!(super::parse_mana(refused).is_err(), "{refused}");
    }
}

/// A Phyrexian symbol is a symbol of its color, counted as Phyrexian: Dismember's
/// {1}{B/P}{B/P} has mana value 3 and is black, and a cost of no Phyrexian symbol is the
/// cost it was.
#[test]
fn mana_reads_phyrexian_symbols() {
    let dismember = mana("{1}{B/P}{B/P}");
    assert_eq!(dismember.symbols, [0, 0, 2, 0, 0, 0]);
    assert_eq!(dismember.phyrexian(), 2);
    assert_eq!(dismember.phyrexian_color(), Some(2));
    assert_eq!(dismember.mana_value(), 3);
    assert_eq!(dismember.color_bits(), 0b00100);
    assert!(!dismember.hybrid.has_pairs());
    assert_ne!(dismember, mana("{1}{B}{B}"));
    assert_eq!(dismember.paying_life(1), mana("{1}{B}"));
    assert_eq!(dismember.paying_life(0), mana("{1}{B}{B}"));
    assert_eq!(dismember.paying_life(2), mana("{1}"));
    let watchers = mana("{2}{U}{U/P}");
    assert_eq!((watchers.symbols[1], watchers.phyrexian()), (2, 1));
    assert_eq!(mana("{1}{B}{B}").phyrexian(), 0);
    assert_eq!(
        format!("{dismember:?}"),
        "ManaCost { generic: 1, symbols: [0, 0, 2, 0, 0, 0], x: 0, phyrexian: 2 }"
    );
    assert_eq!(dismember.plus(mana("{1}")).phyrexian(), 2);
    assert_eq!(mana("{1}").plus(dismember).phyrexian(), 2);
}

/// A cost of no Phyrexian symbol hashes as it did before costs held them.
#[test]
fn a_cost_of_no_phyrexian_symbol_hashes_as_before() {
    use std::hash::{Hash, Hasher};
    fn hash(value: impl Hash) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        value.hash(&mut h);
        h.finish()
    }
    let drain = mana("{1}{U}{U}");
    assert_eq!(hash(drain), hash((drain.generic, drain.symbols, drain.x)));
    let lurrus = mana("{1}{W/B}{W/B}");
    assert_eq!(
        hash(lurrus),
        hash((lurrus.generic, lurrus.symbols, lurrus.x, lurrus.hybrid))
    );
    assert_ne!(hash(mana("{B/P}")), hash(mana("{B}")));
}

#[test]
#[should_panic(expected = "Phyrexian symbols of two colors")]
fn mana_refuses_phyrexian_symbols_of_two_colors() {
    mana("{W/P}{U/P}");
}

#[test]
#[should_panic(expected = "hybrid symbols of one kind")]
fn mana_refuses_phyrexian_beside_hybrid() {
    mana("{B/P}{W/U}");
}

#[test]
#[should_panic(expected = "more hybrid Phyrexian symbols than a cost holds")]
fn mana_refuses_two_hybrid_phyrexian_symbols() {
    mana("{G/U/P}{G/U/P}");
}

#[test]
#[should_panic(expected = "hybrid symbols of one kind")]
fn mana_refuses_hybrid_phyrexian_beside_hybrid() {
    mana("{G/U/P}{W/B}");
}

/// A hybrid Phyrexian symbol is one symbol of both its colors: {2}{R}{R/G/P}{G} has mana value 5,
/// and 2 life leaves {2}{R}{G}. Paid with mana, it is an ordinary hybrid symbol.
#[test]
fn mana_reads_a_hybrid_phyrexian_symbol() {
    let cost = mana("{2}{R}{R/G/P}{G}");
    assert_eq!(cost.symbols, [0, 0, 0, 1, 1, 0]);
    assert_eq!((cost.phyrexian(), cost.phyrexian_color()), (1, None));
    assert_eq!((cost.mana_value(), cost.total(0)), (5, 5));
    assert_eq!(mana("{R/W/P}").color_bits(), 0b01001);
    assert_eq!(mana("{G/R/P}"), mana("{R/G/P}"));
    assert_ne!(cost, mana("{2}{R}{R/G}{G}"));
    assert_eq!(cost.paying_life(0), mana("{2}{R}{R/G}{G}"));
    assert_eq!(cost.paying_life(1), mana("{2}{R}{G}"));
    assert_eq!(cost.plus(mana("{1}")).phyrexian(), 1);
    // Every pair keeps its symbol through the wide payment and back.
    for pair in 0..10 {
        let printed = ManaCost {
            hybrid: super::Hybrid::of_phyrexian_pair(pair),
            ..mana("{1}{W}{U}")
        };
        let wide = printed.try_map_symbols::<u64>().unwrap();
        assert_eq!(wide.prompt_cost(), printed);
        assert_eq!(wide.phyrexian(), 1);
        assert_eq!(wide.paying_life(1).prompt_cost(), mana("{1}{W}{U}"));
        assert_eq!(wide.paying_life(0).prompt_cost(), printed.paying_life(0));
        assert_eq!(wide.paying_life(0).phyrexian(), 0);
    }
}

#[test]
fn mana_reads_snow() {
    assert_eq!(mana("{S}"), ManaCost::NONE.with_snow(1));
    assert_eq!(mana("{1}{S}"), ManaCost::generic(1).with_snow(1));
    assert_eq!(mana("{S}{S}{S}"), ManaCost::NONE.with_snow(3));
    assert!(super::parse_mana("{S}{W/U}").is_err());
    assert!(super::parse_mana("{S}{B/P}").is_err());
    assert!(super::parse_mana("{S/W}").is_err());
}

#[test]
#[should_panic(expected = "a mana symbol closes with a brace")]
fn mana_refuses_an_open_symbol() {
    mana("{1}{U");
}
