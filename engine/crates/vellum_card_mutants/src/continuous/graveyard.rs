//! Neighbours of a permission to cast spells from a graveyard
//! ([`Governed::CastFromGraveyard`]).

use vellum_card::{CostPart, CounterKind, Governed};

use super::{Neighbours, filters, leak_slice};

/// The permission for other spells , for another amount of life or none, and with no
/// counter on the permanent or one of another kind.
pub(super) fn neighbours(what: Governed) -> Neighbours<Governed> {
    let Governed::CastFromGraveyard {
        spells,
        parts,
        enters_with,
    } = what
    else {
        unreachable!("a permission to cast from a graveyard");
    };
    let with = |spells, parts, enters_with| Governed::CastFromGraveyard {
        spells,
        parts,
        enters_with,
    };
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, with(spells, parts, enters_with)))
        .collect();
    if let [CostPart::Life(n)] = *parts {
        out.push((
            "for no more life".to_owned(),
            with(spells, &[], enters_with),
        ));
        for life in [n - 1, n + 1].into_iter().filter(|&life| life > 0) {
            let parts = leak_slice(vec![CostPart::Life(life)]);
            out.push((format!("for {life} life"), with(spells, parts, enters_with)));
        }
    }
    if let Some(kind) = enters_with {
        let other = if kind == CounterKind::Finality {
            CounterKind::Charge
        } else {
            CounterKind::Finality
        };
        out.push((
            "entering with no counter".to_owned(),
            with(spells, parts, None),
        ));
        out.push((
            format!("entering with a {} counter", other.name()),
            with(spells, parts, Some(other)),
        ));
    }
    out
}
