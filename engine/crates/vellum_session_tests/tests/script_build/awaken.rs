//! Awaken changes the targeted land while the spell is still on the stack.

use crate::common::views;
use vellum_cards::library::keywords::extra_costs::AWAKEN;
use vellum_session::protocol::{CardType, Counter, MarkedAbility, Why};
use vellum_session::script::{Act, Fact, Tally};

#[test]
fn both_seats_see_the_tapped_forest_awaken_before_the_spell_leaves() {
    let scenario = AWAKEN
        .iter()
        .find(|s| s.name.ends_with("awakens a tapped Forest"))
        .unwrap();
    let positions = views(scenario, |_, _, _| {});
    for seat in [0, 1] {
        let acts: Vec<_> = positions
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .map(|step| &step.act)
            .collect();
        let (count, land) = acts
            .iter()
            .enumerate()
            .find_map(|(i, act)| match act {
                Act::Count {
                    tally:
                        Tally::Counters {
                            counter: Counter::PlusOne,
                            object,
                            ..
                        },
                } => Some((i, object)),
                _ => None,
            })
            .expect("the land gets its counters");
        assert_eq!(
            acts[..count]
                .iter()
                .filter(|act| matches!(act, Act::Fly { why: Why::Draw, .. }))
                .count(),
            2
        );
        let Act::Set {
            fact: Fact::Object { object },
        } = acts[count + 1]
        else {
            panic!("expected the land to awaken after its counters");
        };
        assert_eq!(object.slot, land.slot);
        assert_eq!(object.pt.map(|pt| (pt.power, pt.toughness)), Some((4, 4)));
        assert_eq!(object.controller, land.controller);
        assert_eq!(object.counters, land.counters);
        assert_eq!(object.counters[0].count, 4);
        assert!(object.tapped && object.types.contains(&CardType::Creature));
        assert!(object.types.contains(&CardType::Land));
        assert!(
            object
                .ability_changes
                .iter()
                .any(|change| change.ability == MarkedAbility::Haste && !change.lost)
        );
        assert!(
            acts[count + 2..]
                .iter()
                .any(|act| matches!(act, Act::Vanish { .. }))
        );
    }
}
