//! The template of an effect that the counters of what it affects keep going
//! ([`Duration::WhileAffectedHas`](crate::Duration::WhileAffectedHas)).

use super::Ctx;
use super::abilities::Part;
use super::filters::Kind;
use super::words::list;
use crate::continuous::Modification;
use crate::effect::Objects;

impl Ctx {
    /// "For as long as that land has a blight counter on it, it loses all land types and
    /// abilities and has "{T}: Add {C}."": the duration names what is affected, and what it does
    /// is said as a static ability says it ([`crate::Duration::WhileAffectedHas`]).
    pub(super) fn modify_while_it_has(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
        kind: crate::CounterKind,
    ) -> String {
        // "That land": the instruction before named the target, which "it" would leave unclear.
        let who = if let Objects::Target(spec) = objects
            && let Some(target) = self.targets.get(spec.index())
        {
            let noun = self.noun(target.filter, Kind::Permanent);
            format!("that {}", noun.singular(Kind::Permanent))
        } else {
            self.objects(objects)
        };
        let mut predicates = Vec::new();
        let mut parts = modifications;
        while let Some((&first, rest)) = parts.split_first() {
            parts = rest;
            if let (Modification::LoseLandTypes, [Modification::LoseAllAbilities, after @ ..]) =
                (first, rest)
            {
                predicates.push("loses all land types and abilities".to_owned());
                parts = after;
                continue;
            }
            let (Part::Clause(said) | Part::Predicate(said)) =
                self.layered_part(first, "it", false);
            predicates.push(said);
        }
        format!(
            "{}, it {}",
            super::words::while_it_has(kind, &who),
            list(&predicates, "and")
        )
    }
}
