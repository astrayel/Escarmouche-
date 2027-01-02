//! cargo run --release -p sim --bin mass -- [effectif|all] [cas|all] [pas] [graine]
use sim::world::mass::*;
use std::time::Instant;
use serde_json::json;

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let arg = |i: usize, default| args.get(i).map(String::as_str).unwrap_or(default);
    let ticks: usize = arg(2,"200").parse().expect("pas");
    let seed: u64 = arg(3,"42").parse().expect("graine");
    assert!((1..=100000).contains(&ticks));
    let counts = if arg(0,"10000") == "all" { LEVELS.to_vec() } else {vec![arg(0,"10000").parse().expect("effectif")]};
    for n in counts {
        for case in if arg(1,"all") == "all" { CASES.to_vec() } else {vec![arg(1,"all")]} {
            let mut w = scenario(case,n,seed).expect("plaine, pont ou front, effectif pair compatible avec la surface disponible");
            let mut phases = [0.;4];
            let mut samples = Vec::with_capacity(ticks);
            let mut late = 0.0_f64;
            let mut peak = 0.0_f64;
            for _ in 0..ticks {
                let start = Instant::now();
                let mut last = start;
                w.step_observed(&[], |i| {
                    let now = Instant::now();
                    phases[i] += (now-last).as_secs_f64()*1000.;
                    last = now;
                });
                let ms = start.elapsed().as_secs_f64()*1000.;
                late = (late + ms - 50.).max(0.);
                peak = peak.max(late);
                samples.push(ms);
            }
            samples.sort_unstable_by(f64::total_cmp);
            let avg = |x: f64| (x*1000./ticks as f64).round()/1000.;
            let start=Instant::now();
            let snapshot=w.save();
            let save_ms=start.elapsed().as_secs_f64()*1000.;
            let bytes=snapshot.len();
            let start=Instant::now();
            let restored=sim::world::World::restore(&snapshot).expect("relecture de la sauvegarde");
            let restore_ms=start.elapsed().as_secs_f64()*1000.;
            assert_eq!(restored.hash(),w.hash());
            drop(restored);
            let pairs = overlaps(&mut w);
            println!("{}",json!({"case":case,"units":n,"ticks":ticks,"seed":seed,
                "mean_ms":avg(samples.iter().sum()),"p95_ms":samples[(95*ticks).div_ceil(100)-1],
                "max_ms":samples[ticks-1],"late_ms":late,"peak_late_ms":peak,
                "index_ms":avg(phases[0]),"units_ms":avg(phases[1]),"effects_ms":avg(phases[2]),
                "vision_zones_ms":avg(phases[3]),"alive":w.units.iter().filter(|u|u.alive).count(),
                "save_ms":save_ms,"restore_ms":restore_ms,"overlaps":pairs,"crossed":crossed(&w),"save_bytes":bytes,"hash":format!("{:016x}",w.hash())}));
        }
    }
}
