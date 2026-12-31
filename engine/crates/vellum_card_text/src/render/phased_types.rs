//! Passages that phase permanents out by card type: Equipoise's choice of what a player has in
//! excess of you, and Teferi's Realm's choice of a type (CR 702.26b).

use super::Ctx;
use super::words::list;
use crate::effect::{Amount, Effect, Objects, PickLimit, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{SpecIx, Subtype, Types};

/// The word for one of the card types these passages phase out.
fn type_word(types: Types) -> Option<&'static str> {
    [
        (Types::LAND, "land"),
        (Types::ARTIFACT, "artifact"),
        (Types::CREATURE, "creature"),
        (Types::ENCHANTMENT, "enchantment"),
    ]
    .into_iter()
    .find_map(|(each, word)| (each == types).then_some(word))
}

/// The type of which one step of Equipoise has you choose as many permanents of target player's
/// as they control more of than you, and phase them out.
fn excess_of(choose: &Effect, then: &Effect) -> Option<&'static str> {
    let &Effect::ChooseCards {
        player: Players::You,
        among,
        count: Amount::Difference(&Amount::Count(&theirs), &Amount::Count(&yours)),
        limit: PickLimit::Exactly,
        ..
    } = choose
    else {
        return None;
    };
    let Objects::InZoneOf {
        zone: Zone::Battlefield,
        players,
        filter: filter @ Filter::Types(types),
    } = among
    else {
        return None;
    };
    let mine = Objects::InZoneOf {
        zone: Zone::Battlefield,
        players: &Players::You,
        filter,
    };
    (*players == Players::Target(SpecIx::new(0))
        && theirs == among
        && yours == mine
        && matches!(then, Effect::PhaseOut(Objects::Those)))
    .then(|| type_word(types))
    .flatten()
}

/// The type of an instruction that phases out all nontoken permanents of one type, and for
/// enchantments only those that aren't Auras.
fn nontoken_type_phased(effect: &Effect) -> Option<String> {
    let &Effect::PhaseOut(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    }) = effect
    else {
        return None;
    };
    match *parts {
        [Filter::Types(types), Filter::Not(&Filter::Token)] if types != Types::ENCHANTMENT => {
            type_word(types).map(str::to_owned)
        }
        [
            Filter::Types(Types::ENCHANTMENT),
            Filter::Not(&aura),
            Filter::Not(&Filter::Token),
        ] if aura == Filter::Subtype(Subtype::Aura) => Some("non-Aura enchantment".to_owned()),
        _ => None,
    }
}

impl Ctx {
    /// "For each land target player controls in excess of the number you control, choose a land
    /// that player controls, then the chosen permanents phase out. Repeat this process for
    /// artifacts and creatures."
    pub(super) fn excess_phased_out(effects: &[Effect]) -> Option<Vec<String>> {
        if effects.len() < 4 || effects.len() % 2 != 0 {
            return None;
        }
        let types: Vec<&str> = effects
            .chunks(2)
            .map(|pair| excess_of(&pair[0], &pair[1]))
            .collect::<Option<_>>()?;
        let (first, rest) = types.split_first()?;
        let rest: Vec<String> = rest.iter().map(|word| format!("{word}s")).collect();
        Some(vec![
            format!(
                "for each {first} target player controls in excess of the number you control, \
                 choose a {first} that player controls, then the chosen permanents phase out"
            ),
            format!("repeat this process for {}", list(&rest, "and")),
        ])
    }

    /// "That player chooses artifact, creature, land, or non-Aura enchantment. All nontoken
    /// permanents of that type phase out."
    pub(super) fn chooses_a_type_to_phase(
        &mut self,
        player: Players,
        effects: &[Effect],
    ) -> Option<String> {
        let types: Vec<String> = effects
            .iter()
            .map(nontoken_type_phased)
            .collect::<Option<_>>()?;
        let who = self.player(player);
        Some(format!(
            "{who} chooses {}. All nontoken permanents of that type phase out",
            list(&types, "or")
        ))
    }
}
