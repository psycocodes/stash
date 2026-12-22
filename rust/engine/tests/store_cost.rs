//! What the job list costs with a long history. Run:
//! `DL_BENCH_DIR=<folder on a disk> cargo test --release -p download-engine --test store_cost -- --ignored --nocapture`

use download_engine::{Caps, Engine, Options};
use std::time::Instant;

#[test]
#[ignore = "timing measurement, not a check"]
fn with_2000_jobs() {
    let dir = std::env::var_os("DL_BENCH_DIR").map_or_else(std::env::temp_dir, Into::into).join(format!("dl-cost-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let e = Engine::open(&dir, Caps::default()).unwrap();
    for i in 0..2000 {
        // As finished downloads look: a title, a site and a saved file.
        e.record_import(&format!("A typical video title number {i} with some words"), vec![format!("content://com.android.externalstorage.documents/tree/primary%3ADownload/document/primary%3ADownload%2Fvideo{i}.mp4")], None);
    }
    let time = |what: &str, f: &mut dyn FnMut(usize)| {
        let mut us: Vec<f64> = (0..201)
            .map(|i| {
                let t = Instant::now();
                f(i);
                t.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        us.sort_by(f64::total_cmp);
        println!("{what}: median {:.0} us (p10 {:.0}, p90 {:.0})", us[100], us[20], us[180]);
    };
    time("submit one link and save", &mut |i| _ = e.submit(&format!("https://example.com/{i}"), &Options::default()).unwrap());
    let rev = e.changes_since(0).rev;
    time("change feed, nothing new", &mut |_| assert!(e.changes_since(rev).jobs.is_empty()));
    time("whole job list", &mut |_| assert!(e.jobs().len() > 2000));
    let id = e.jobs().last().unwrap().id;
    time("pause or resume one and save", &mut |i| e.control(id, if i % 2 == 0 { "pause" } else { "resume" }).unwrap());
    time("read the words of a request", &mut |_| _ = e.links("save video at 720p https://youtu.be/jNQXAC9IVRw").unwrap());
    let t = Instant::now();
    drop(e);
    let e = Engine::open(&dir, Caps::default()).unwrap();
    println!("open: {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    let links: Vec<String> = (0..500).map(|i| format!("https://example.com/list/{i}")).collect();
    let t = Instant::now();
    e.submit(&links.join("\n"), &Options::default()).unwrap();
    println!("submit 500 links at once: {:.1} ms", t.elapsed().as_secs_f64() * 1e3);
    let mut store = download_engine::jobs::Store::load(&dir).unwrap();
    let mut us: Vec<f64> = (0..201)
        .map(|i| {
            store.jobs[1000].progress = Some(i as f32 / 201.0);
            let t = Instant::now();
            store.save(&dir).unwrap();
            t.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    us.sort_by(f64::total_cmp);
    println!("save after one job's progress moved: median {:.0} us (p10 {:.0}, p90 {:.0})", us[100], us[20], us[180]);
    drop(e);
    let _ = std::fs::remove_dir_all(&dir);
}
