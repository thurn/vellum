//! The costs with {S} symbols that the engine can take payment of.

use super::{Checked, Malformed, both};
use crate::definition::Face;
use crate::{Ability, AbilityKind, Cost, CostPart, ManaCost};

/// Whether the abilities of `face` have {S} only where the engine can pay it: an activated ability
/// with no cost beside its mana but what its own permanent and its controller's life pay, and
/// cumulative upkeep. A spell's costs may have it wherever they have mana.
pub(super) const fn face(face: &Face) -> Checked {
    both(abilities(face.abilities), abilities(face.grants))
}

/// Whether the engine can take payment of `cost` as a spell or ability resolves, which looks for no
/// snow mana yet.
pub(super) const fn as_it_resolves(cost: &Cost) -> Checked {
    if has_snow(&cost.mana) {
        return Err(Malformed::NotYet(
            "{S} in a cost paid as an effect resolves",
        ));
    }
    Ok(())
}

const fn has_snow(cost: &ManaCost) -> bool {
    cost.hybrid.snow() > 0
}

const fn abilities(abilities: &[Ability]) -> Checked {
    let mut i = 0;
    while i < abilities.len() {
        if let Err(malformed) = ability(&abilities[i]) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

const fn ability(ability: &Ability) -> Checked {
    let cost = &ability.cost().mana;
    if !has_snow(cost) {
        return Ok(());
    }
    // A mana ability's price is paid while another cost is, which counts no snow mana.
    if !matches!(ability.kind(), AbilityKind::Activated) && !ability.is_cumulative_upkeep() {
        return Err(Malformed::NotYet(
            "{S} in the cost of anything but cumulative upkeep or an activated ability that is no mana ability",
        ));
    }
    // What a chosen object costs may be the snow source itself, and the payments that weigh the two
    // together ask only for mana of the right colors.
    let parts = ability.cost().parts();
    let mut i = 0;
    while i < parts.len() {
        if !matches!(parts[i], CostPart::This(_) | CostPart::Life(_)) {
            return Err(Malformed::NotYet(
                "{S} beside a cost paid with other objects",
            ));
        }
        i += 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::Malformed;
    use crate::definition::Shape;
    use crate::effect::build::{gain_life, you};
    use crate::{Ability, CardDef, Cost, CostPart, Effect, Face, ManaColor, ManaSet, mana};

    const ONE: Effect = gain_life(you(), 1);

    fn checked(faces: &'static [Face]) -> Result<(), Malformed> {
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces,
            tokens: &[],
        }
        .check()
    }

    fn of(ability: Ability) -> Result<(), Malformed> {
        let abilities: &'static [Ability] = Box::leak(Box::new([ability]));
        checked(Box::leak(Box::new([Face::EMPTY.abilities(abilities)])))
    }

    #[test]
    fn an_activated_ability_and_a_spell_have_snow_symbols() {
        let activated = |cost| of(Ability::activated(Cost::of(mana(cost), &[])).effect(&ONE));
        for cost in ["{S}", "{1}{S}", "{X}{S}", "{S}{S}{S}", "{U}{S}", "{C}{S}"] {
            assert_eq!(activated(cost), Ok(()), "{cost}");
        }
        let taps = Cost::of(mana("{1}{S}"), &[CostPart::TAP]);
        assert_eq!(of(Ability::activated(taps).effect(&ONE)), Ok(()));
        let discards = Cost::of(mana("{1}{S}"), &[CostPart::DiscardAtRandom(1)]);
        let discards = of(Ability::activated(discards).effect(&ONE));
        assert!(matches!(discards, Err(Malformed::NotYet(_))));
        assert_eq!(
            of(Ability::cumulative_upkeep(Cost::mana(mana("{S}")))),
            Ok(())
        );
        let blue = ManaSet::one(ManaColor::Blue);
        let makes = of(Ability::mana(Cost::of(mana("{S}"), &[]), blue));
        assert!(matches!(makes, Err(Malformed::NotYet(_))));
        let spell = checked(const { &[Face::EMPTY.cost(mana("{1}{S}"))] });
        assert_eq!(spell, Ok(()));
    }
}
