//! End-to-end local resolution benchmark. Repository creation is not timed.
use std::error::Error;
use std::fs;
use std::time::Instant;

use rez_next_runtime::RezRuntime;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let families: usize = std::env::args()
        .nth(1)
        .as_deref()
        .unwrap_or("500")
        .parse()?;
    let samples: usize = std::env::args().nth(2).as_deref().unwrap_or("21").parse()?;
    if samples == 0 {
        return Err("samples must be positive".into());
    }
    let repo = tempfile::tempdir()?;
    for i in 0..families + 2 {
        let name = format!("tool_{i}");
        let dir = repo.path().join(&name).join("1.0");
        fs::create_dir_all(&dir)?;
        let body = if i == 0 {
            "requires = ['tool_1-1']\nstudio_channel = 'stable'\ndef commands():\n    env.TEST_ACTIVATED = 'yes'"
        } else {
            ""
        };
        fs::write(
            dir.join("package.py"),
            format!("name = '{name}'\nversion = '1.0'\n{body}\n"),
        )?;
    }
    let runtime = RezRuntime::new([repo.path()])?.with_parent_environment(Default::default());
    let session = runtime.session();
    for cached in [false, true] {
        for snapshot in [false, true] {
            let mut times = Vec::with_capacity(samples);
            for i in 0..=samples {
                let start = Instant::now();
                let result = if cached {
                    session.resolve(["tool_0"]).await?
                } else {
                    runtime.resolve(["tool_0"]).await?
                };
                if snapshot {
                    let snapshot = result.into_snapshot();
                    assert_eq!(snapshot.packages.len(), 2);
                    assert_eq!(snapshot.environment["TEST_ACTIVATED"], "yes");
                    let package = snapshot
                        .packages
                        .iter()
                        .find(|package| package.name == "tool_0")
                        .expect("benchmark package must be present");
                    assert_eq!(
                        package.metadata.get("studio_channel"),
                        Some(&serde_json::json!("stable"))
                    );
                } else {
                    assert_eq!(result.context().package_count(), 2);
                    assert_eq!(result.environment()["TEST_ACTIVATED"], "yes");
                }
                let elapsed = start.elapsed();
                if i != 0 {
                    times.push(elapsed);
                }
            }
            times.sort();
            println!(
                "unrelated={families} cached={cached} snapshot={snapshot} samples={samples} median_us={} p95_us={}",
                times[samples / 2].as_micros(),
                times[(samples * 95).div_ceil(100) - 1].as_micros()
            );
        }
    }
    Ok(())
}
