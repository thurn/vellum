//! The costs with {S} symbols that the engine can take payment of.

use super::{Checked, Malformed, both};
use crate::definition::Face;
use crate::{Ability, AbilityKind, Cost, CostPart, Governed, ManaCost};

/// Whether `face` has {S} only where the engine can pay it: an activated ability whose other
/// symbols are generic, with no cost beside its mana but what its own permanent and its controller's
/// life pay. A mana cost is paid as a spell is cast, which looks for no snow mana yet.
pub(super) const fn face(face: &Face) -> Checked {
    if has_snow(&face.cost) {
        return Err(Malformed::NotYet("{S} in a mana cost"));
    }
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
    if let Some(rule) = ability.rule()
        && matches!(rule.what, Governed::SpendSnowAsAnyColor(_))
    {
        return Err(Malformed::NotYet("Governed::SpendSnowAsAnyColor"));
    }
    let cost = &ability.cost().mana;
    if !has_snow(cost) {
        return Ok(());
    }
    // A mana ability's price is paid while another cost is, which counts no snow mana.
    if !matches!(ability.kind(), AbilityKind::Activated) {
        return Err(Malformed::NotYet(
            "{S} in the cost of anything but an activated ability that is no mana ability",
        ));
    }
    // One mana from a snow source can't pay both a {U} and an {S}, and a plan is asked only how much
    // snow mana it spends in all.
    if cost.color_bits() != 0 || cost.symbols[crate::ManaColor::Colorless.index()] > 0 {
        return Err(Malformed::NotYet("{S} beside colored or colorless symbols"));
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
    use crate::{
        Ability, CardDef, Cost, CostPart, Effect, Face, Filter, Governed, ManaColor, ManaSet,
        Players, RuleChange, When, mana,
    };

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
    fn only_an_activated_ability_has_snow_beside_generic_mana() {
        let activated = |cost| of(Ability::activated(Cost::of(mana(cost), &[])).effect(&ONE));
        for cost in ["{S}", "{1}{S}", "{X}{S}", "{S}{S}{S}"] {
            assert_eq!(activated(cost), Ok(()), "{cost}");
        }
        for cost in ["{U}{S}", "{C}{S}"] {
            assert!(matches!(activated(cost), Err(Malformed::NotYet(_))));
        }
        let taps = Cost::of(mana("{1}{S}"), &[CostPart::TAP]);
        assert_eq!(of(Ability::activated(taps).effect(&ONE)), Ok(()));
        let discards = Cost::of(mana("{1}{S}"), &[CostPart::DiscardAtRandom(1)]);
        let discards = of(Ability::activated(discards).effect(&ONE));
        assert!(matches!(discards, Err(Malformed::NotYet(_))));
        let blue = ManaSet::one(ManaColor::Blue);
        let makes = of(Ability::mana(Cost::of(mana("{S}"), &[]), blue));
        assert!(matches!(makes, Err(Malformed::NotYet(_))));
        let spell = checked(const { &[Face::EMPTY.cost(mana("{1}{S}"))] });
        assert!(matches!(spell, Err(Malformed::NotYet(_))));
    }

    #[test]
    fn spending_snow_mana_as_any_color_waits_for_its_rules() {
        static RULE: RuleChange = RuleChange {
            players: Players::You,
            what: Governed::SpendSnowAsAnyColor(Filter::Any),
            when: When::AsUsual,
        };
        let rule = of(Ability::rule_change(&RULE));
        assert!(matches!(rule, Err(Malformed::NotYet(_))));
    }
}
