//! How mana may be spent, with the permissions to play from exile that say it.

use super::super::Ctx;
use crate::continuous::Governed;
use crate::continuous::RuleChange;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::render::filters::Kind;

impl Ctx {
    /// How mana may be spent, with the permissions to play from exile that say it.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each rule a card may change"
    )]
    pub(super) fn mana_spending_rule(&mut self, rule: &RuleChange, who: &str) -> String {
        match rule.what {
            // "You can spend mana of any type to cast creature spells."
            Governed::SpendAnyTypeToCast(filter) => {
                let spells = self.noun(filter, Kind::Spell).plural(Kind::Spell);
                format!("{who} can spend mana of any type to cast {spells}")
            }
            Governed::SpendAnyTypeForOneSpell => format!(
                "for one spell this turn, {who} may spend mana as though it were mana of any type \
                 to pay that spell's mana cost"
            ),
            Governed::SpendAsAnyColorForAnything => {
                format!("{who} may spend mana as though it were mana of any color")
            }
            Governed::SpendOnlyAs { color } => {
                let color = crate::render::words::mana_color(color);
                format!(
                    "{who} may spend {color} mana as though it were mana of any color. {who} may \
                     spend other mana only as though it were colorless mana"
                )
            }
            Governed::SpendColorAsColor { from, to } => {
                let [from, to] = [from, to].map(crate::render::words::mana_color);
                format!("{who} may spend {from} mana as though it were {to} mana")
            }
            // "You may spend mana as though it were mana of any color to cast Case spells."
            Governed::SpendAsAnyColorToCast(filter) => self.spends_as_any_color(who, filter),
            // "You may play cards you don't own with stash counters on them from exile, and mana
            // of any type can be spent to cast those spells."
            Governed::PlayFromExile { cards, any_mana } => {
                self.play_from_exile(who, cards, any_mana)
            }
            Governed::CastFromExile {
                cards,
                snow_as_any_color,
            } => self.cast_from_exile(who, cards, snow_as_any_color),
            Governed::PlayFromExileOnceEachTurn { cards, any_color } => {
                self.play_from_exile_once_each_turn(who, cards, any_color)
            }
            Governed::PlayFromYourExile { cards, spells } => {
                self.play_from_your_exile(who, cards, spells)
            }
            // "To pay the activation costs of this artifact's abilities": its own alone.
            Governed::SpendAsAnyColor(Filter::OneOf(&Objects::This)) => format!(
                "{who} may spend mana as though it were mana of any color to pay the activation \
                 costs of {}'s abilities",
                self.this
            ),
            Governed::SpendAsAnyColor(filter) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!(
                    "{who} may spend mana as though it were mana of any color to activate abilities of {permanents}"
                )
            }
            Governed::SpendAnyTypeToActivate(of) => self.spends_any_type_to_activate(of),
            Governed::SpendColorAsAnyColor(color, of) => {
                self.spends_color_to_activate(who, color, of)
            }
            _ => unreachable!("a rule of another group"),
        }
    }
}
