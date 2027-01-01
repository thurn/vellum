use vellum_cards::CARDS;
use vellum_scenario::Slots;
#[test]
fn tmp() {
    for s in vellum_cards::library::counted_reductions::DELIRIUM_FROM_GRAVEYARD {
        let all: Vec<_> = Slots::ALL.into_iter().map(|x| format!("{:#?}", vellum_scenario::trace_with(&CARDS, s, x).map_err(|e| e.to_string()))).collect();
        for (i, o) in all.iter().enumerate().skip(1) {
            let a: Vec<_> = all[0].lines().collect();
            let b: Vec<_> = o.lines().collect();
            if a != b {
                let k = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(0);
                println!("{} {i} at {k}:\nA {:?}\nB {:?}", s.name, &a[k.saturating_sub(15)..(k + 8).min(a.len())], &b[k.saturating_sub(15)..(k + 8).min(b.len())]);
            }
        }
    }
}
