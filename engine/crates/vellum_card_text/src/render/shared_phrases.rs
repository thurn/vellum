//! Phrases that follow from the shape of an instruction wherever it stands: a sacrifice unless
//! mana was spent, damage that one object "would deal", what every player returns from their
//! graveyard, and what a player who had to sacrifice or discard "can't" do.

use super::Ctx;
use super::conditions::controls::another_declined;
use super::filters::Kind;
use super::words::mana_text;
use crate::effect::{
    Amount, Condition, Effect, Objects, PickLimit, Players, PreventSide, Prevention, Recipients,
};
use crate::{Filter, Zone};
use vellum_card::DamageInstruction;

/// "Sacrifice it unless {U} was spent to cast it": a sacrifice of this object that happens only
/// when that mana was not spent, as the ability resolves. It is no intervening "if": CR 603.4
/// says that rule "only applies to an “if” clause that immediately follows a trigger
/// condition." The ability triggers either way.
pub(super) fn sacrificed_unless_spent(condition: Condition, then: &Effect) -> Option<String> {
    let Condition::Not(&Condition::SpentMana(cost)) = condition else {
        return None;
    };
    matches!(then, Effect::Sacrifice(Objects::This)).then(|| {
        format!(
            "sacrifice it unless {} was spent to cast it",
            mana_text(cost)
        )
    })
}

impl Ctx {
    /// "Prevent all combat damage target creature would deal this turn. Prevent all combat
    /// damage that would be dealt to target creature this turn.": beside a shield for another
    /// target, the damage a target deals is said as what it "would deal".
    pub(super) fn one_deals_none_another_is_dealt_none(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(dealer @ Objects::Target(first)),
                prevention: Prevention::All,
                from: None,
                side: PreventSide::By,
                combat_only,
                then: None,
            }),
            shield @ Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(Objects::Target(second)),
                prevention: Prevention::All,
                side: PreventSide::To,
                ..
            }),
        ] = effects
        else {
            return None;
        };
        if first == second {
            return None;
        }
        let damage = if *combat_only {
            "combat damage"
        } else {
            "damage"
        };
        let dealer = self.objects(*dealer);
        let mut clauses = vec![format!(
            "prevent all {damage} {dealer} would deal this turn"
        )];
        clauses.extend(self.effect(shield));
        Some(clauses)
    }

    /// "Return all artifact and enchantment cards from your graveyard to the battlefield": every
    /// card of your graveyard that the filter accepts, said as those of all graveyards are.
    pub(super) fn returns_all_from_your_graveyard(&mut self, objects: Objects) -> Option<String> {
        let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter,
        } = objects
        else {
            return None;
        };
        let said = self.objects(Objects::All {
            zone: Zone::Graveyard,
            filter,
        });
        let cards = said
            .strip_suffix(" in all graveyards")
            .filter(|cards| cards.starts_with("all "))?;
        Some(format!(
            "return {cards} from your graveyard to the battlefield"
        ))
    }

    /// "Each player returns all creature cards from their graveyard to their hand": cards of
    /// every graveyard go back to their owners (CR 400.3: "If an object would go to any
    /// library, graveyard, or hand other than its owner's, it goes to its owner's
    /// corresponding zone.").
    pub(super) fn each_player_returns_all(&mut self, objects: Objects, to: &str) -> Option<String> {
        let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::EachPlayer,
            ..
        } = objects
        else {
            return None;
        };
        let said = self.objects(objects);
        let cards = said.strip_suffix(" in each player's graveyard")?;
        let cards = cards.strip_prefix("all ").unwrap_or(cards);
        Some(format!(
            "each player returns all {cards} from their graveyard to {to}"
        ))
    }

    /// [`Ctx::each_player_returns_all`] to the battlefield, as the cards were printed.
    pub(super) fn returns_from_every_graveyard(
        &mut self,
        objects: Objects,
        transformed: bool,
        under: Option<Players>,
    ) -> Option<String> {
        if transformed || under.is_some() {
            return None;
        }
        self.each_player_returns_all(objects, "the battlefield")
    }

    /// "That player discards a card with that name": a player who chooses one card of their own
    /// hand and discards it.
    pub(super) fn discards_one_of_their_choice(
        &mut self,
        choice: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let &Effect::ChooseCards {
            player,
            among:
                Objects::InZoneOf {
                    zone: Zone::Hand,
                    players,
                    filter,
                },
            count: Amount::Fixed(1),
            limit: PickLimit::Exactly,
            ..
        } = choice
        else {
            return None;
        };
        if !matches!(next, Effect::DiscardCards(Objects::Those)) {
            return None;
        }
        if player == Players::You || player != *players {
            return None;
        }
        let clause = self.clause(player, ("discard", "discards"), |c| {
            let kind = Kind::Card(Some(Zone::Hand));
            c.noun(filter, kind).indefinite(kind)
        });
        self.plural = false;
        self.discarded = Some(false);
        self.discard_not_yours = true;
        self.those_named = None;
        self.hand_discarder = Some(player);
        Some(clause)
    }

    /// "If they can't", "if the player can't": another player had to sacrifice or discard and
    /// did not, which was no choice of theirs.
    pub(super) fn could_not(
        &self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<&'static str> {
        if condition != Condition::Not(&Condition::Did) {
            return None;
        }
        let player = match previous? {
            Effect::SacrificeChosen { player, .. }
            | Effect::Discard { player, .. }
            | Effect::DiscardAtRandom { player, .. }
            | Effect::DiscardAnyNumberAtRandom { player } => *player,
            Effect::DiscardCards(Objects::Those) => self.hand_discarder?,
            _ => return None,
        };
        match player {
            Players::Target(_) => Some("they can't"),
            Players::ThatPlayer => Some("the player can't"),
            _ => None,
        }
    }

    /// Whether another player declined or could not do what `previous` asked of them, so that
    /// "you" is said of what `then` has you do. "If the player can't, sacrifice this creature"
    /// needs no "you".
    pub(super) fn declined_by_another(
        &self,
        condition: Condition,
        previous: Option<&Effect>,
        then: &Effect,
    ) -> bool {
        another_declined(condition, previous)
            || self.could_not(condition, previous).is_some()
                && !matches!(then, Effect::Sacrifice(Objects::This))
    }

    /// Whether `after` asks if the player `before` made sacrifice or discard could not.
    pub(super) fn asks_whether_could(&self, after: &Effect, before: &Effect) -> bool {
        matches!(after, Effect::If { condition, .. }
            if self.could_not(*condition, Some(before)).is_some())
    }

    /// The mana value of the one card just discarded: "that card's" where it was taken at
    /// random or another player discarded it, else "the discarded card's".
    pub(super) fn discarded_mana_value(&self) -> String {
        let card = if self.discard_not_yours {
            "that card's"
        } else {
            "the discarded card's"
        };
        format!("{card} mana value")
    }

    /// Whether the last sacrifice was an instruction another player followed, so that what
    /// they sacrificed is "that creature".
    pub(super) fn sacrificed_by_another(&self) -> bool {
        matches!(
            self.sacrificers,
            Some(Players::Target(_) | Players::ThatPlayer)
        )
    }

    /// "[Its] power", and "that creature's power" of what another player sacrificed.
    pub(super) fn power_of(&mut self, objects: Objects) -> String {
        // "The total power of the creatures sacrificed this way": each player's, together.
        if objects == Objects::Sacrificed
            && self.sacrificers == Some(Players::EachPlayer)
            && let Some(what) = &self.sacrificed
        {
            let what = super::words::plural(what);
            return format!("the total power of the {what} sacrificed this way");
        }
        let mut whose = self.objects_possessive(objects);
        if objects == Objects::Sacrificed && self.sacrificed_by_another() {
            whose = whose.replacen("the sacrificed", "that", 1);
        }
        format!("{whose} power")
    }

    /// "[Its] toughness", and "that creature's toughness" of an attacking or blocking creature
    /// that another player sacrificed.
    pub(super) fn toughness_of(&mut self, objects: Objects) -> String {
        if let Objects::Matching(Objects::Sacrificed, Filter::Whose(&Players::You)) = objects {
            return "the toughness of the creature you sacrificed this way".to_owned();
        }
        let mut whose = self.objects_possessive(objects);
        if objects == Objects::Sacrificed && self.sacrificed_by_another() {
            for chosen in ["attacking", "blocking"] {
                whose = whose.replacen(&format!("the sacrificed {chosen}"), "that", 1);
            }
            whose = whose.replacen("the sacrificed", "that", 1);
        }
        format!("{whose} toughness")
    }
}
