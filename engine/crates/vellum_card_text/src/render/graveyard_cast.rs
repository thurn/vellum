//! What an effect that lets a card be cast from a graveyard for a keyword says: "gains flashback
//! until end of turn. The flashback cost is equal to its mana cost", and "gains flashback {0} until
//! end of turn instead".

use super::Ctx;
use super::filters::Kind;
use super::lent;
use super::words::{capitalized, duration_suffix, list};
use crate::characteristics::Types;
use crate::continuous::Duration;
use crate::continuous::FlashbackCost;
use crate::cost::{Cost, escape_exiles};
use crate::effect::{CastTerms, Condition, Effect, GraveyardKeyword, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Creature cards in your graveyard gain "You may cast this card from your graveyard" until
    /// end of turn": a permission to cast the creature cards that are there now
    /// ([`Effect::PermitCast`]), and no card that arrives later.
    pub(super) fn graveyard_cards_gain_cast(
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Option<String> {
        let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter: Filter::Types(Types::CREATURE),
        } = cards
        else {
            return None;
        };
        (player == Players::You && duration == Duration::EndOfTurn && terms == CastTerms::PLAIN)
            .then(|| {
                "creature cards in your graveyard gain \"you may cast ~ from your graveyard\" \
                 until end of turn"
                    .to_owned()
            })
    }

    /// "Target instant card in your graveyard gains flashback until end of turn. The
    /// flashback cost is equal to its mana cost." and the same of harmonize: "Its harmonize cost
    /// is equal to its mana cost." Flashback for a cost of its own is one sentence.
    pub(super) fn gain_graveyard_cast(
        &mut self,
        cards: Objects,
        keyword: GraveyardKeyword,
    ) -> Vec<String> {
        // "Each instant and sorcery card in your graveyard gains flashback", one at a time.
        let (plural, what) = match cards {
            Objects::All {
                zone: zone @ Zone::Graveyard,
                filter,
            } => (
                false,
                format!("each {}", self.every_object(zone, filter, false)),
            ),
            _ => (self.is_plural(cards), self.objects(cards)),
        };
        let gains = if plural { "gain" } else { "gains" };
        let name = keyword.name();
        let whose = match keyword {
            GraveyardKeyword::Flashback(
                cost @ (FlashbackCost::Generic(_) | FlashbackCost::Mana(_)),
            ) => {
                let flashback = lent::flashback(cost);
                return vec![format!("{what} {gains} {flashback} until end of turn")];
            }
            GraveyardKeyword::Flashback(FlashbackCost::ItsManaCost) => "the",
            GraveyardKeyword::Harmonize => "its",
        };
        vec![
            format!("{what} {gains} {name} until end of turn"),
            format!("{whose} {name} cost is equal to its mana cost"),
        ]
    }

    /// "'Escape—{3}{B}, Exile four other cards from your graveyard.'": an escape with a mana cost
    /// of its own, as an effect gives it.
    pub(super) fn escape_ability(&mut self, mana: crate::ManaCost, exiles: u8) -> String {
        let paid = self.cost_actions(Cost::of_parts(escape_exiles(exiles)));
        let mana = super::words::mana_text(mana);
        format!("\"Escape—{mana}, {}.\"", capitalized(&list(&paid, ", ")))
    }

    /// "Until end of turn, each creature card in your graveyard gains 'Escape—{3}{B}, Exile four
    /// other cards from your graveyard.'"
    pub(super) fn gains_escape_at(
        &mut self,
        cards: Objects,
        (mana, exiles): (crate::ManaCost, u8),
        duration: Duration,
    ) -> String {
        let kind = Kind::Card(None);
        let card = if let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter,
        } = cards
        {
            let card = self.noun(filter, kind).each_one(kind);
            format!("each {card} in your graveyard")
        } else {
            self.objects(cards)
        };
        let escape = self.escape_ability(mana, exiles);
        let lasting = duration_suffix(duration, &self.this);
        format!("{}, {card} gains {escape}", lasting.trim_start())
    }

    /// "Target creature card in your graveyard gains escape until end of turn. The escape cost
    /// is equal to its mana cost plus exile two other cards from your graveyard."
    pub(super) fn gains_escape(
        &mut self,
        cards: Objects,
        exiles: u8,
        duration: Duration,
    ) -> Vec<String> {
        let gains = if self.is_plural(cards) {
            "gain"
        } else {
            "gains"
        };
        let what = self.objects(cards);
        let lasting = duration_suffix(duration, &self.this);
        let paid = self.cost_actions(Cost::of_parts(escape_exiles(exiles)));
        vec![
            format!("{what} {gains} escape{lasting}"),
            format!(
                "the escape cost is equal to its mana cost plus {}",
                list(&paid, "and")
            ),
        ]
    }

    /// "[Card] gains flashback until end of turn. The flashback cost is equal to its mana cost.
    /// That card gains flashback {0} until end of turn instead if [condition]": the same card
    /// given flashback for its mana cost, or for a cost of its own under a condition.
    pub(super) fn flashback_instead_if(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            &Effect::GainGraveyardCast {
                objects,
                keyword:
                    GraveyardKeyword::Flashback(
                        cost @ (FlashbackCost::Generic(_) | FlashbackCost::Mana(_)),
                    ),
            },
            Some(
                instruction @ &Effect::GainGraveyardCast {
                    objects: same,
                    keyword: GraveyardKeyword::Flashback(FlashbackCost::ItsManaCost),
                },
            ),
        ) = (then, otherwise)
        else {
            return None;
        };
        if objects != same || self.is_plural(objects) {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        clauses.push(format!(
            "that card gains {} until end of turn instead if {condition}",
            lent::flashback(cost)
        ));
        Some(clauses)
    }
}
