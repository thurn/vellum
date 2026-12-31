//! Instruction counts of the champion benchmark (`vellum_bench::lucca`) with Gungraun:
//! `just bench-count --bench lucca_counts`. The `decide` group has one benchmark per pairing
//! of the Legacy decks, counting the champion's two decisions there; the gate is their sum.
//! `dandan` counts Dandân's eight decisions and `commander` eight of four-player Commander,
//! each as a trend. Only `choose` is counted: loading the
//! corpus, reaching each decision and building the agents run with collection off, turned on
//! and off around `choose` with Callgrind's client requests. Divide by the steps for
//! the count per step: with `LUCCA_STEPS` set to a file, each benchmark appends its line of them
//! (`steps_line`), so that the gate need not build `lucca_steps` as well.
//!
//! The `profile` group is for `callgrind_annotate` and is not gated: the champion's softmax
//! rollouts from the reached decisions, the engine alone replaying such rollouts, and the
//! rollout policy alone (`vellum_bench::lucca::profile`). Valgrind needs Linux; elsewhere this
//! is a stub.

#[cfg(target_os = "linux")]
use {
    gungraun::prelude::*,
    gungraun::{Callgrind, EntryPoint},
    std::fs::OpenOptions,
    std::hint::black_box,
    std::io::Write as _,
    vellum_bench::callgrind::{Request, client_request},
    vellum_bench::lucca::profile::{self as subjects, Profile},
    vellum_bench::lucca::{Job, MINIATURE, WORK, Workload, measure_set, steps_line},
};

/// The steps the decisions spent, counting only their `choose`.
#[cfg(target_os = "linux")]
fn measure(w: &Workload) -> u64 {
    let steps = measure_set(black_box(w), WORK, 1, Some(MINIATURE), &mut || {
        client_request(Request::ToggleCollect);
    })
    .iter()
    .map(|m| m.work)
    .sum();
    if let Some(path) = std::env::var_os("LUCCA_STEPS") {
        // Benchmarks that run at the same time share the file, so each appends in one write.
        let line = steps_line(w, steps) + "\n";
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(line.as_bytes()))
            .unwrap_or_else(|e| panic!("LUCCA_STEPS: {e}"));
    }
    steps
}

/// `subject` with collection on, the profile built before.
#[cfg(target_os = "linux")]
fn counted(subject: impl FnOnce() -> u64) -> u64 {
    client_request(Request::ToggleCollect);
    let out = subject();
    client_request(Request::ToggleCollect);
    out
}

// One benchmark per pairing, named as `lucca::file_name` names its file with underscores for
// hyphens. (Gungraun's macros reject doc comments here.)
#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::dimir_hogaak_dimir_hogaak(Workload::new(Job::Pairing(0)))]
#[bench::dimir_hogaak_legacy_omni_aluren(Workload::new(Job::Pairing(1)))]
#[bench::dimir_hogaak_legacy_jeskai_control(Workload::new(Job::Pairing(2)))]
#[bench::dimir_hogaak_legacy_deadguy_ale(Workload::new(Job::Pairing(3)))]
#[bench::dimir_hogaak_legacy_eldrazi_aggro(Workload::new(Job::Pairing(4)))]
#[bench::dimir_hogaak_legacy_lands(Workload::new(Job::Pairing(5)))]
#[bench::dimir_hogaak_legacy_badgermole_elves(Workload::new(Job::Pairing(6)))]
#[bench::dimir_hogaak_legacy_doomsday(Workload::new(Job::Pairing(7)))]
#[bench::dimir_hogaak_legacy_beseech_storm(Workload::new(Job::Pairing(8)))]
#[bench::dimir_hogaak_legacy_cephalid_breakfast(Workload::new(Job::Pairing(9)))]
#[bench::dimir_hogaak_legacy_mystic_forge(Workload::new(Job::Pairing(10)))]
#[bench::dimir_hogaak_legacy_goblin_welder(Workload::new(Job::Pairing(11)))]
#[bench::legacy_omni_aluren_legacy_omni_aluren(Workload::new(Job::Pairing(12)))]
#[bench::legacy_omni_aluren_legacy_jeskai_control(Workload::new(Job::Pairing(13)))]
#[bench::legacy_omni_aluren_legacy_deadguy_ale(Workload::new(Job::Pairing(14)))]
#[bench::legacy_omni_aluren_legacy_eldrazi_aggro(Workload::new(Job::Pairing(15)))]
#[bench::legacy_omni_aluren_legacy_lands(Workload::new(Job::Pairing(16)))]
#[bench::legacy_omni_aluren_legacy_badgermole_elves(Workload::new(Job::Pairing(17)))]
#[bench::legacy_omni_aluren_legacy_doomsday(Workload::new(Job::Pairing(18)))]
#[bench::legacy_omni_aluren_legacy_beseech_storm(Workload::new(Job::Pairing(19)))]
#[bench::legacy_omni_aluren_legacy_cephalid_breakfast(Workload::new(Job::Pairing(20)))]
#[bench::legacy_omni_aluren_legacy_mystic_forge(Workload::new(Job::Pairing(21)))]
#[bench::legacy_omni_aluren_legacy_goblin_welder(Workload::new(Job::Pairing(22)))]
#[bench::legacy_jeskai_control_legacy_jeskai_control(Workload::new(Job::Pairing(23)))]
#[bench::legacy_jeskai_control_legacy_deadguy_ale(Workload::new(Job::Pairing(24)))]
#[bench::legacy_jeskai_control_legacy_eldrazi_aggro(Workload::new(Job::Pairing(25)))]
#[bench::legacy_jeskai_control_legacy_lands(Workload::new(Job::Pairing(26)))]
#[bench::legacy_jeskai_control_legacy_badgermole_elves(Workload::new(Job::Pairing(27)))]
#[bench::legacy_jeskai_control_legacy_doomsday(Workload::new(Job::Pairing(28)))]
#[bench::legacy_jeskai_control_legacy_beseech_storm(Workload::new(Job::Pairing(29)))]
#[bench::legacy_jeskai_control_legacy_cephalid_breakfast(Workload::new(Job::Pairing(30)))]
#[bench::legacy_jeskai_control_legacy_mystic_forge(Workload::new(Job::Pairing(31)))]
#[bench::legacy_jeskai_control_legacy_goblin_welder(Workload::new(Job::Pairing(32)))]
#[bench::legacy_deadguy_ale_legacy_deadguy_ale(Workload::new(Job::Pairing(33)))]
#[bench::legacy_deadguy_ale_legacy_eldrazi_aggro(Workload::new(Job::Pairing(34)))]
#[bench::legacy_deadguy_ale_legacy_lands(Workload::new(Job::Pairing(35)))]
#[bench::legacy_deadguy_ale_legacy_badgermole_elves(Workload::new(Job::Pairing(36)))]
#[bench::legacy_deadguy_ale_legacy_doomsday(Workload::new(Job::Pairing(37)))]
#[bench::legacy_deadguy_ale_legacy_beseech_storm(Workload::new(Job::Pairing(38)))]
#[bench::legacy_deadguy_ale_legacy_cephalid_breakfast(Workload::new(Job::Pairing(39)))]
#[bench::legacy_deadguy_ale_legacy_mystic_forge(Workload::new(Job::Pairing(40)))]
#[bench::legacy_deadguy_ale_legacy_goblin_welder(Workload::new(Job::Pairing(41)))]
#[bench::legacy_eldrazi_aggro_legacy_eldrazi_aggro(Workload::new(Job::Pairing(42)))]
#[bench::legacy_eldrazi_aggro_legacy_lands(Workload::new(Job::Pairing(43)))]
#[bench::legacy_eldrazi_aggro_legacy_badgermole_elves(Workload::new(Job::Pairing(44)))]
#[bench::legacy_eldrazi_aggro_legacy_doomsday(Workload::new(Job::Pairing(45)))]
#[bench::legacy_eldrazi_aggro_legacy_beseech_storm(Workload::new(Job::Pairing(46)))]
#[bench::legacy_eldrazi_aggro_legacy_cephalid_breakfast(Workload::new(Job::Pairing(47)))]
#[bench::legacy_eldrazi_aggro_legacy_mystic_forge(Workload::new(Job::Pairing(48)))]
#[bench::legacy_eldrazi_aggro_legacy_goblin_welder(Workload::new(Job::Pairing(49)))]
#[bench::legacy_lands_legacy_lands(Workload::new(Job::Pairing(50)))]
#[bench::legacy_lands_legacy_badgermole_elves(Workload::new(Job::Pairing(51)))]
#[bench::legacy_lands_legacy_doomsday(Workload::new(Job::Pairing(52)))]
#[bench::legacy_lands_legacy_beseech_storm(Workload::new(Job::Pairing(53)))]
#[bench::legacy_lands_legacy_cephalid_breakfast(Workload::new(Job::Pairing(54)))]
#[bench::legacy_lands_legacy_mystic_forge(Workload::new(Job::Pairing(55)))]
#[bench::legacy_lands_legacy_goblin_welder(Workload::new(Job::Pairing(56)))]
#[bench::legacy_badgermole_elves_legacy_badgermole_elves(Workload::new(Job::Pairing(57)))]
#[bench::legacy_badgermole_elves_legacy_doomsday(Workload::new(Job::Pairing(58)))]
#[bench::legacy_badgermole_elves_legacy_beseech_storm(Workload::new(Job::Pairing(59)))]
#[bench::legacy_badgermole_elves_legacy_cephalid_breakfast(Workload::new(Job::Pairing(60)))]
#[bench::legacy_badgermole_elves_legacy_mystic_forge(Workload::new(Job::Pairing(61)))]
#[bench::legacy_badgermole_elves_legacy_goblin_welder(Workload::new(Job::Pairing(62)))]
#[bench::legacy_doomsday_legacy_doomsday(Workload::new(Job::Pairing(63)))]
#[bench::legacy_doomsday_legacy_beseech_storm(Workload::new(Job::Pairing(64)))]
#[bench::legacy_doomsday_legacy_cephalid_breakfast(Workload::new(Job::Pairing(65)))]
#[bench::legacy_doomsday_legacy_mystic_forge(Workload::new(Job::Pairing(66)))]
#[bench::legacy_doomsday_legacy_goblin_welder(Workload::new(Job::Pairing(67)))]
#[bench::legacy_beseech_storm_legacy_beseech_storm(Workload::new(Job::Pairing(68)))]
#[bench::legacy_beseech_storm_legacy_cephalid_breakfast(Workload::new(Job::Pairing(69)))]
#[bench::legacy_beseech_storm_legacy_mystic_forge(Workload::new(Job::Pairing(70)))]
#[bench::legacy_beseech_storm_legacy_goblin_welder(Workload::new(Job::Pairing(71)))]
#[bench::legacy_cephalid_breakfast_legacy_cephalid_breakfast(Workload::new(Job::Pairing(72)))]
#[bench::legacy_cephalid_breakfast_legacy_mystic_forge(Workload::new(Job::Pairing(73)))]
#[bench::legacy_cephalid_breakfast_legacy_goblin_welder(Workload::new(Job::Pairing(74)))]
#[bench::legacy_mystic_forge_legacy_mystic_forge(Workload::new(Job::Pairing(75)))]
#[bench::legacy_mystic_forge_legacy_goblin_welder(Workload::new(Job::Pairing(76)))]
#[bench::legacy_goblin_welder_legacy_goblin_welder(Workload::new(Job::Pairing(77)))]
fn pairing(w: Workload) -> u64 {
    black_box(measure(&w))
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::forgetful_fish(Workload::new(Job::Dandan))]
fn shared_deck(w: Workload) -> u64 {
    black_box(measure(&w))
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::four_players(Workload::new(Job::Commander))]
fn free_for_all(w: Workload) -> u64 {
    black_box(measure(&w))
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::corpus(Profile::new(Workload::all()))]
fn rollouts(p: Profile) -> u64 {
    let mut m = p.memory();
    black_box(counted(|| subjects::roll(black_box(&p), &mut m)))
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::corpus(Profile::new(Workload::all()))]
fn next_apply(p: Profile) -> u64 {
    let mut m = p.memory();
    black_box(counted(|| subjects::replay(black_box(&p), &mut m)))
}

#[cfg(target_os = "linux")]
#[library_benchmark]
#[bench::corpus(Profile::new(Workload::all()))]
fn policy(p: Profile) -> u64 {
    black_box(counted(|| subjects::decide(black_box(&p))))
}

// On ARM64, Callgrind mistook successive calls to the same function for recursion and kept
// collecting past it (as an earlier benchmark found), so every group toggles collection at explicit
// boundaries instead of counting from an entry point.
#[cfg(target_os = "linux")]
library_benchmark_group!(
    name = decide,
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::with_args(["collect-atstart=no"]).entry_point(EntryPoint::None)),
    benchmarks = [pairing]
);

#[cfg(target_os = "linux")]
library_benchmark_group!(
    name = dandan,
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::with_args(["collect-atstart=no"]).entry_point(EntryPoint::None)),
    benchmarks = [shared_deck]
);

#[cfg(target_os = "linux")]
library_benchmark_group!(
    name = commander,
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::with_args(["collect-atstart=no"]).entry_point(EntryPoint::None)),
    benchmarks = [free_for_all]
);

#[cfg(target_os = "linux")]
library_benchmark_group!(
    name = profile,
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::with_args(["collect-atstart=no"]).entry_point(EntryPoint::None)),
    benchmarks = [rollouts, next_apply, policy]
);

#[cfg(target_os = "linux")]
main!(
    library_benchmark_groups = decide,
    dandan,
    commander,
    profile
);

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("lucca_counts: Gungraun needs Valgrind, on Linux; run `just bench-count`");
}
