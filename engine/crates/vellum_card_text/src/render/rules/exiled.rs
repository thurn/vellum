//! Permissions to play or cast the cards that something exiled.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::Governed;
use crate::continuous::RuleChange;

impl Ctx {
    /// Permissions to play or cast the cards that something exiled.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each rule a card may change"
    )]
    pub(super) fn exiled_permission(&mut self, rule: &RuleChange, who: &str) -> String {
        match rule.what {
            // "You may cast cards exiled with Azula and you may cast them as though they had
            // flash." The mana that may be spent is its own sentence ([`Self::static_clauses`]).
            Governed::CastExiledWithThis { flash, lands, .. } => {
                let as_flash = if flash {
                    format!(" and {who} may cast them as though they had flash")
                } else {
                    String::new()
                };
                let play = if lands { "play" } else { "cast" };
                format!("{who} may {play} cards exiled with {}{as_flash}", self.this)
            }
            what @ (Governed::PlayExiledWithThis | Governed::PlayOpponentLibraryTop { .. }) => {
                self.plays_for_any_color(who, what)
            }
            Governed::PlayExiledWithThisForLess(less) => self.exiled_for_less(who, less),
            Governed::PlayOneExiledWithThis => {
                format!("{who} may play a card exiled with {}", self.this)
            }
            Governed::CastOneExiledWithThis(spells) => {
                let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
                format!(
                    "{who} may cast {spell} from among cards exiled with {}",
                    self.this
                )
            }
            Governed::PlayOwnedExiledWithThis => {
                format!("{who} may play cards {who} own exiled with {}", self.this)
            }
            Governed::CastOncePerType(objects) => {
                let cards = self.objects(objects);
                format!(
                    "for each nonland card type, {who} may cast a spell of that type from among \
                     {cards} without paying its mana cost"
                )
            }
            Governed::PlayFromHandOf { opponent } => {
                let whose = self.possessive(opponent);
                format!("{who} may play lands and cast spells from {whose} hand")
            }
            Governed::LookAtExiledWithThis => {
                format!("{who} may look at cards exiled with {}", self.this)
            }
            Governed::CastOwnedExiledWithThis {
                spells,
                enters_with,
            } => self.cast_owned_exiled(who, spells, enters_with),
            Governed::PlayExiledFreeOnceOnYourTurn => self.exiled_free(who, rule.players),
            Governed::LinkedCast(linked) => self.linked_cast(who, linked),
            Governed::PlayLinkedOneSpellPerTurn => self.exiled_one_spell(who),
            Governed::OneForeignCastFromLinkedExile => {
                crate::render::plays::one_foreign_exiled(&self.this)
            }
            Governed::LinkedPlayOnOwnTurn => crate::render::plays::one_linked_play(&self.this),
            Governed::PlayOwnExiledWithThis => self.own_exiled(who, rule.players),
            Governed::PlayOwnExiledThisTurn => self.own_exiled_this_turn(who, rule.players),
            _ => unreachable!("a rule of another group"),
        }
    }
}
