//! Whether a mana cost has one of its symbols twice, as "No card in your starting deck has more
//! than one of the same mana symbol in its mana cost." asks.

use super::ManaCost;

impl ManaCost {
    /// Whether the cost has more than one of some mana symbol ([CR 107.4]): "The mana symbols are
    /// {W}, {U}, {B}, {R}, {G}, and {C}; the numerical symbols {0}, {1}, {2}, {3}, {4}, and so on;
    /// the variable symbol {X}; the hybrid symbols ...". Symbols are compared as they are written:
    /// {X}{X} and {R/G}{R/G} repeat one, while {G}{R/G} and {W}{W/P} do not. Its generic mana is
    /// one numerical symbol, however much it is.
    ///
    /// [CR 107.4]: https://yawgatog.com/resources/magic-rules/#R1074
    pub fn repeats_a_symbol(&self) -> bool {
        let phyrexian = self.phyrexian();
        let phyrexian_color = self.phyrexian_color();
        let of_color = (self.symbols.iter().enumerate()).any(|(color, &n)| {
            // A Phyrexian symbol is counted among those of its color, but is another symbol.
            let apart = if phyrexian_color == Some(color) {
                phyrexian
            } else {
                0
            };
            n.saturating_sub(apart) > 1
        });
        let monocolored = self.hybrid.monocolored();
        of_color
            || self.x > 1
            || phyrexian > 1
            || self.snow() > 1
            || self.hybrid.pairs().any(|(_, n)| n > 1)
            || (0..5).any(|color| monocolored.count(color) > 1)
    }
}

#[cfg(test)]
mod tests {
    use crate::mana::mana;

    #[test]
    fn a_cost_repeats_a_symbol_only_if_it_is_written_twice() {
        for cost in [
            "",
            "{12}",
            "{4}{R/G}",
            "{X}{R}",
            "{W}{U}{B}{R}{G}{C}",
            "{G}{R/G}",
            "{W}{W/P}",
            "{2/W}{2/U}",
            "{W/U}{U/B}",
            "{3}{S}",
        ] {
            assert!(!mana(cost).repeats_a_symbol(), "{cost}");
        }
        for cost in [
            "{R}{R}",
            "{X}{X}{R}",
            "{R/G}{R/G}",
            "{C}{C}",
            "{2/W}{2/W}",
            "{S}{S}",
            "{1}{G/P}{G/P}",
        ] {
            assert!(mana(cost).repeats_a_symbol(), "{cost}");
        }
    }
}
