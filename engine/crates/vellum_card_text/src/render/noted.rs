//! The words of conditions that read a note the turn keeps, of what a permanent takes from the last
//! creature card exiled with it, and of the player with the lowest life total.

use super::Ctx;
use crate::continuous::{ChosenKind, Duration, Modification};
use crate::effect::{Amount, Condition, Effect, Objects, PlayerDamage, Players};
use crate::filter::Filter;

/// [`Objects::LastExiledCreatureWithThis`].
pub(super) const LAST_EXILED: &str = "the last creature card exiled with it";

impl Ctx {
    /// "Note one of its creature types that hasn't been noted for this artifact".
    pub(super) fn note_type_of(&mut self, objects: Objects) -> String {
        format!(
            "note one of {} creature types that hasn't been noted for {}",
            self.objects_possessive(objects),
            self.this
        )
    }

    /// "You had no cards in hand at the beginning of this turn", "you were the monarch as the turn
    /// began", "cast a spell this turn with the
    /// same name as that card" and "drew a card in their draw step this turn", or with `is` false the
    /// opposite of each.
    pub(super) fn noted_this_turn(&mut self, condition: Condition, is: bool) -> String {
        match condition {
            Condition::DrewInDrawStep(players) => {
                let drew = if is { "drew" } else { "didn't draw" };
                format!(
                    "{} {drew} a card in their draw step this turn",
                    self.player(players)
                )
            }
            Condition::HadNoCardsInHandAtTurnStart(players) => {
                let cards = if is { "no cards" } else { "a card" };
                format!(
                    "{} had {cards} in hand at the beginning of this turn",
                    self.player(players)
                )
            }
            Condition::BeganAsMonarch(players) => {
                let were = match (players, is) {
                    (Players::You, true) => "were",
                    (Players::You, false) => "weren't",
                    (_, true) => "was",
                    (_, false) => "wasn't",
                };
                format!(
                    "{} {were} the monarch as the turn began",
                    self.player(players)
                )
            }
            Condition::PlayerCastSameNameThisTurn(players, &objects) => {
                format!(
                    "{} {}",
                    self.player(players),
                    self.cast_the_name_of(objects, is)
                )
            }
            Condition::DamageHistory(PlayerDamage::ByThis) => {
                let has = if is { "has" } else { "hasn't" };
                format!("it {has} dealt damage to you this game")
            }
            Condition::DamageHistory(PlayerDamage::BySpellThisTurn(spells)) => {
                let were = if is { "were" } else { "weren't" };
                let spell = super::words::with_article(&self.one_spell(spells));
                format!("you {were} dealt damage this turn by {spell}")
            }
            _ => unreachable!("the caller names the conditions that a note answers"),
        }
    }

    /// "Red instant or sorcery spell", of the spells that a question about damage accepts.
    pub(super) fn one_spell(&mut self, spells: &Filter) -> String {
        let kind = super::filters::Kind::Spell;
        self.noun(*spells, kind).singular(kind)
    }

    /// "Cast a spell this turn with the same name as that card".
    pub(super) fn cast_the_name_of(&mut self, objects: Objects, is: bool) -> String {
        let cast = if is { "cast" } else { "didn't cast" };
        let what = if objects == Objects::Those {
            "that card".to_owned()
        } else {
            self.same_name_as(objects)
        };
        format!("{cast} a spell this turn with the same name as {what}")
    }

    /// "Has the creature types of the last creature card exiled with it", where `has` is the verb.
    pub(super) fn taken_creature_types(&mut self, has: &str, of: Objects) -> String {
        format!("{has} the creature types of {}", self.objects(of))
    }

    /// "Has the power, toughness, and creature types of the last creature card exiled with it. It's
    /// still a Shapeshifter", and how many of `parts` say that. `has` is the verb and a space.
    pub(super) fn taken_from_exiled(
        &mut self,
        parts: &[Modification],
        has: &str,
    ) -> Option<(String, usize)> {
        let [
            Modification::CopyCreatureTypesFrom(&of),
            Modification::AddSubtypeWord(word),
            Modification::SetBasePt(&Amount::Power(power), &Amount::Toughness(toughness)),
            ..,
        ] = *parts
        else {
            return None;
        };
        (power == of && toughness == of).then(|| {
            let said = format!(
                "{has}the power, toughness, and creature types of {}. it's still a {}",
                self.objects(of),
                word.read(&self.words).name()
            );
            (said, 3)
        })
    }

    /// "The player with the lowest life total gains control of this creature. If two or more players
    /// are tied for lowest life total, you choose one of them, and that player gains control of this
    /// creature": the choice among those players and the instruction that names the one chosen.
    pub(super) fn lowest_life_gains_control(
        &mut self,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        if let Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::Player,
            among: Some(Filter::Whose(Players::LeastLife)),
        } = effect
            && let Effect::Modify {
                objects,
                modifications: [Modification::ControlBy(Players::Chosen)],
                duration: Duration::Indefinite,
            } = *next
        {
            let what = self.objects(objects);
            let lowest = self.player(Players::LeastLife);
            Some(format!(
                "{lowest} gains control of {what}. if two or more players are tied for lowest life \
                 total, you choose one of them, and that player gains control of {what}"
            ))
        } else {
            None
        }
    }
}
