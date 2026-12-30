//! What a permanent is attached to, as a static ability asks it: "each Equipment attached to it", a
//! count read apart for each permanent the ability affects, and "each Aura you control that's
//! attached to a creature", which asks what kind of permanent the host is.
//!
//! Implements: none. Names the shapes of the filters, which the layers read.

use vellum_card::{Filter, Objects, Zone};

/// The part of an [`attached_to_it`] filter that asks what a permanent is attached to: each
/// permanent the static ability affects (see CR 301.5, see CR 303.4).
pub const ATTACHED_TO_IT: Filter = Filter::AttachedTo(&Objects::Those);

/// The parts of the filter of "[permanents] attached to it", if `objects` says that:
/// [`ATTACHED_TO_IT`] and what else the filter asks. "It" is each permanent the static ability
/// affects.
pub fn attached_to_it(objects: &Objects) -> Option<&'static [Filter]> {
    if let Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    } = objects
        && parts.contains(&ATTACHED_TO_IT)
    {
        Some(parts)
    } else {
        None
    }
}

/// What the host must be, if `filter` asks whether a permanent is attached to one of those that
/// another filter accepts: "that's attached to a creature". Both permanents are read from the layer
/// results, each with its own controller and types, so your Aura on an opponent's creature passes
/// (see CR 303.4e).
pub const fn attached_to_a(filter: Filter) -> Option<Filter> {
    if let Filter::AttachedTo(&Objects::All {
        zone: Zone::Battlefield,
        filter: host,
    }) = filter
    {
        Some(host)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use vellum_card::{
        Amount, Comparison, Condition, Keywords, LayerSpec, Modification, Players, Stat, StatValue,
        Subtype, Types,
    };

    use super::*;
    use crate::static_ability::{Inputs, Unapplied, applied};

    const fn permanents(filter: Filter) -> Objects {
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        }
    }

    /// "Each Aura you control that's attached to a creature" is read in an amount, in an "as long
    /// as" and in the set an ability affects.
    #[test]
    fn the_layers_read_what_a_host_is() {
        static YOUR_AURAS: Objects = permanents(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Whose(&Players::You),
            Filter::AttachedTo(&permanents(Filter::Types(Types::CREATURE))),
        ]));
        static COUNT: Amount = Amount::Count(&YOUR_AURAS);
        static BONUS: &[Modification] = &[Modification::plus_pt_by(&COUNT, &COUNT)];
        let gains = |affected, condition| LayerSpec {
            affected,
            condition,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        };
        let counting = LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: BONUS,
        };
        let while_two = Condition::Compare(COUNT, Comparison::AtLeast, Amount::Fixed(2));
        for spec in [
            counting,
            gains(Objects::This, Some(while_two)),
            gains(YOUR_AURAS, None),
        ] {
            assert_eq!(applied(&spec), Ok(()), "{spec:?}");
            assert_eq!(Inputs::of_effect(&spec), Inputs::NONE, "{spec:?}");
        }
    }

    /// What a host is asked marks the layer results stale as it would if it were asked of the
    /// permanent itself, and a host's power is refused as the permanent's own is.
    #[test]
    fn a_host_is_asked_only_what_the_layers_read() {
        static TAPPED: Objects = permanents(Filter::Tapped);
        static ATTACKING: Objects = permanents(Filter::Attacking);
        static BLOCKING: Objects = permanents(Filter::Blocking);
        static COUNTERED: Objects = permanents(Filter::WithCounter(None));
        static ATTACKED: Objects = permanents(Filter::AttackedThisTurn);
        static STRONG: Objects = permanents(Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::AtLeast,
            value: StatValue::Number(4),
        });
        let on = |hosts: &'static Objects| LayerSpec {
            affected: permanents(Filter::AttachedTo(hosts)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        };
        for (hosts, inputs) in [
            (&TAPPED, Inputs::TAPPED),
            (&ATTACKING, Inputs::ATTACKERS),
            (&BLOCKING, Inputs::BLOCKS),
            (&COUNTERED, Inputs::ANY_COUNTERS),
            (&ATTACKED, Inputs::TURN),
        ] {
            let spec = on(hosts);
            assert_eq!(applied(&spec), Ok(()), "{spec:?}");
            assert_eq!(Inputs::of_effect(&spec), inputs, "{spec:?}");
        }
        assert_eq!(applied(&on(&STRONG)), Err(Unapplied::Affected));
    }

    /// A power that such a count defines is also the power of a card that is no permanent (see
    /// CR 604.3), and nothing reads hosts there.
    #[test]
    fn a_defined_power_may_not_ask_what_a_host_is() {
        static HOSTS: Objects = permanents(Filter::Types(Types::CREATURE));
        static ATTACHED: Objects = permanents(Filter::AttachedTo(&HOSTS));
        static POWER: &[Modification] =
            &[vellum_card::phrases::power_is(&Amount::Count(&ATTACHED))];
        let spec = LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: POWER,
        };
        assert_eq!(applied(&spec), Err(Unapplied::Amount));
    }
}
