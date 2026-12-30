//! The ability of a card that deals the damage its shield prevents.

use crate::check::{
    creates_prevented_tokens, deals_to_spells_target, delays_prevented_damage,
    exiles_prevented_cards, gains_prevented_life, puts_prevented_counters,
};
use crate::index::AbilityIx;

use super::{CardDef, Face, FaceIx};

impl Face {
    /// How many of the face's abilities are "if damage is prevented this way, [this] deals that
    /// much damage to any target" ([`crate::effect::build::deals_prevented_damage_to_target`]).
    pub(crate) const fn deals_prevented(&self) -> usize {
        let mut found = 0;
        let mut i = 0;
        while i < self.abilities.len() {
            if deals_to_spells_target(&self.abilities[i]) {
                found += 1;
            }
            i += 1;
        }
        found
    }
}

impl CardDef {
    /// The one ability of the card that is "if damage is prevented this way, [this] deals that much
    /// damage to any target". A shield against a chosen source does not say which it is, so the
    /// check of [`crate::effect::build::prevent_next_to_yours_from_chosen_source_then`] asks that
    /// the card have no other.
    pub fn deals_prevented(&self) -> Option<(FaceIx, AbilityIx)> {
        self.faces.iter().zip(0..).find_map(|(face, at)| {
            let ability = face.abilities.iter().position(deals_to_spells_target)?;
            Some((FaceIx(at), AbilityIx::new(u8::try_from(ability).ok()?)))
        })
    }

    /// Whether the ability at `ability` of that face puts a counter on the permanent a shield is on
    /// for each 1 damage the shield prevents ([`crate::effect::build::counters_for_prevented`]).
    pub fn puts_prevented(&self, face: FaceIx, ability: AbilityIx) -> bool {
        (self.faces.get(usize::from(face.0)))
            .and_then(|face| face.abilities.get(ability.index()))
            .is_some_and(puts_prevented_counters)
    }

    /// Whether the ability at `ability` of that face leaves what a shield prevents to a delayed
    /// ability ([`crate::effect::build::delay_prevented`]).
    pub fn delays_prevented(&self, face: FaceIx, ability: AbilityIx) -> bool {
        (self.faces.get(usize::from(face.0)))
            .and_then(|face| face.abilities.get(ability.index()))
            .is_some_and(delays_prevented_damage)
    }

    /// Whether the ability at `ability` of that face creates tokens for each 1 damage a shield
    /// prevents (`Ability::replacing(&Replacement::IF_PREVENTED).effect(&create_tokens_arriving(you(), token, Amount::Carried, Arrival::NONE))`).
    pub fn creates_prevented(&self, face: FaceIx, ability: AbilityIx) -> bool {
        (self.faces.get(usize::from(face.0)))
            .and_then(|face| face.abilities.get(ability.index()))
            .is_some_and(creates_prevented_tokens)
    }

    /// The ability of the card that gains life equal to the damage a shield prevents:
    /// `Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife { player: Players::You, amount: Amount::Carried })`.
    /// Or the one that exiles as many cards from the top of its controller's library
    /// ([`crate::effect::build::exile_prevented_from_library`]).
    pub fn gains_or_exiles_prevented(&self) -> Option<(FaceIx, AbilityIx)> {
        self.faces.iter().zip(0..).find_map(|(face, at)| {
            let ability = (face.abilities.iter())
                .position(|a| gains_prevented_life(a) || exiles_prevented_cards(a))?;
            Some((FaceIx(at), AbilityIx::new(u8::try_from(ability).ok()?)))
        })
    }
}
