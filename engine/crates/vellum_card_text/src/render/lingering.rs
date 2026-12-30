//! The sentences of a static ability whose effect outlasts its permanent.

use super::Ctx;
use crate::effect::{Amount, Objects};
use crate::{Ability, Filter, LayerSpec, Modification, Types};

/// "Each noncreature artifact loses all abilities and becomes an artifact creature with power and
/// toughness each equal to its mana value", if `layer` does that.
pub(super) fn artifacts_awaken(layer: &LayerSpec) -> Option<String> {
    const NONCREATURE_ARTIFACTS: Filter = Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Types(Types::CREATURE)),
    ]);
    let its_mana_value = Amount::ManaValue(Objects::Those);
    let awakens = matches!(
        layer.modifications,
        [
            Modification::LoseAllAbilities,
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(power, toughness),
        ] if **power == its_mana_value && **toughness == its_mana_value
    );
    (awakens && layer.affected == crate::effect::build::permanents(NONCREATURE_ARTIFACTS)).then(
        || {
            "each noncreature artifact loses all abilities and becomes an artifact creature with \
             power and toughness each equal to its mana value"
                .to_owned()
        },
    )
}

impl Ctx {
    /// "[Effect]. If this enchantment leaves the battlefield, this effect continues until end of
    /// turn", as Titania's Song says.
    pub(super) fn lingering(&mut self, ability: &Ability) -> Vec<String> {
        let mut clauses = self.static_clauses(ability);
        if let Some(effect) = clauses.pop() {
            clauses.push(format!(
                "{effect}. If {} leaves the battlefield, this effect continues until end of turn",
                self.this_word()
            ));
        }
        clauses
    }
}
