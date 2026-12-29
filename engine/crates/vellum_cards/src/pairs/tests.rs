use super::*;
use vellum_card::Colors;

#[test]
fn pair_seeds_replay_and_open_on_the_selected_cards() {
    let index = &*INDEX;
    let mut played = 0;
    let mut misses = 0;
    for seed in 0..200 {
        let Some(scenario) = index.one(seed) else {
            continue;
        };
        let miss = seed % 4 == 0;
        let pair = index.draw(&mut SplitMix64::new(seed), miss).unwrap();
        assert_eq!(scenario.name, format!("Pair {seed}"));
        assert_eq!(
            pair.first(&scenario.actions[..1]),
            Some(scenario.actions[0])
        );
        if played == 0 {
            let again = scenarios(1, seed).pop().unwrap();
            assert_eq!(scenario.setup, again.setup);
            assert_eq!(scenario.actions, again.actions);
        }
        played += 1;
        misses += usize::from(miss);
    }
    assert!(played >= 100, "{played} of 200 seeds opened on the pair");
    assert!(misses > 0 && misses < played);
}

#[test]
fn red_protection_can_draw_a_red_adventure_and_cast_that_face() {
    let index = &*INDEX;
    let reader = index
        .readers
        .entries()
        .find(|r| {
            r.filter == Filter::Colors(Colors::RED)
                && r.card.face().abilities.iter().any(|a| {
                    a.layer().is_some_and(|layer| {
                        layer.modifications.contains(&Modification::AddProtection(
                            Protection::Colors(Colors::RED),
                        ))
                    })
                })
        })
        .expect("a permanent with protection from red");
    let mut cast = false;
    for partner in index.partners.entries().filter(|p| {
        p.def.shape == Shape::Adventure
            && p.ix == FaceIx::BACK
            && p.face().defined_colors().intersects(Colors::RED)
    }) {
        let pair = reader.pair(partner, P0, false).unwrap();
        assert!(pair.hand);
        assert!(reader.pair(partner, P0, true).is_none());
        let setup = pair.setup(1);
        if let Some(script) = play(
            SplitMix64::new(1),
            &setup,
            Script::Pair(&|actions| pair.first(actions)),
        ) {
            assert!(partner.casts(script.actions[0]));
            cast = true;
            break;
        }
    }
    assert!(cast, "the Adventure can be the first spell");
}

#[test]
fn a_near_miss_fails_only_one_characteristic() {
    const RED_CREATURE: Filter =
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]);
    let index = &*INDEX;
    let reader = Reader {
        card: index.readers.entries().next().unwrap().card,
        filter: RED_CREATURE,
        spell: false,
        can_play: true,
    };
    let mut seen = [false; 3];
    for partner in index.partners.entries() {
        if partner.def.name == reader.card.def.name || !partner.can_start() {
            continue;
        }
        let face = partner.face();
        let failed = usize::from(!face.types.contains(Types::CREATURE))
            + usize::from(!face.defined_colors().intersects(Colors::RED));
        assert_eq!(reader.pair(partner, P0, false).is_some(), failed == 0);
        assert_eq!(reader.pair(partner, P0, true).is_some(), failed == 1);
        seen[failed] = true;
        if seen == [true; 3] {
            return;
        }
    }
    panic!("missing a case among zero, one and two failures");
}
