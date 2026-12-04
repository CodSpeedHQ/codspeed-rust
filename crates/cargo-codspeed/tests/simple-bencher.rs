use assert_cmd::assert::OutputAssertExt;
use predicates::str::contains;

mod helpers;
use helpers::*;

const DIR: &str = "tests/simple-bencher.in";

#[test]
fn test_simple_run_without_build() {
    let dir = setup(DIR, Project::Simple);
    cargo_codspeed(&dir)
        .arg("run")
        .assert()
        .failure()
        .stderr(contains("Error: No benchmarks found for the simulation mode. Run `cargo codspeed build -m simulation` first."));
    teardown(dir);
}

#[test]
fn test_simple_build() {
    let dir = setup(DIR, Project::Simple);
    cargo_codspeed(&dir)
        .arg("build")
        .assert()
        .success()
        .stderr(contains("Built 2 benchmark suite(s)"));
    teardown(dir);
}

#[test]
fn test_simple_build_and_run() {
    let dir = setup(DIR, Project::Simple);
    cargo_codspeed(&dir).arg("build").assert().success();
    cargo_codspeed(&dir)
        .arg("run")
        .assert()
        .success()
        .stderr(contains("Finished running 2 benchmark suite(s)"));
    teardown(dir);
}

#[test]
fn test_simple_build_single() {
    let dir = setup(DIR, Project::Simple);
    cargo_codspeed(&dir)
        .arg("build")
        .args(["--bench", "another_bencher_example"])
        .assert()
        .success()
        .stderr(contains("Built 1 benchmark suite(s)"))
        .stderr(contains("another_bencher_example"));
    teardown(dir);
}

#[test]
fn test_simple_build_and_run_single() {
    let dir = setup(DIR, Project::Simple);
    cargo_codspeed(&dir)
        .arg("build")
        .args(["--bench", "another_bencher_example"])
        .assert()
        .success();
    cargo_codspeed(&dir)
        .arg("run")
        .args(["--bench", "another_bencher_example"])
        .assert()
        .success()
        .stderr(contains("Finished running 1 benchmark suite(s)"))
        .stderr(contains("another_bencher_example"));
    teardown(dir);
}

#[test]
fn test_simple_cargo_bench_no_run() {
    let dir = setup(DIR, Project::Simple);
    std::process::Command::new("cargo")
        .arg("bench")
        .arg("--no-run")
        .current_dir(&dir)
        .assert()
        .success();
    teardown(dir);
}

#[test]
fn test_bencher_walltime_filtered_run_reports_result() {
    let dir = setup(DIR, Project::Simple);
    let suite = "another_bencher_example";
    let profile_folder = std::path::Path::new(&dir).join("profile");
    cargo_codspeed(&dir)
        .args(["build", "-m", "walltime", "--bench", suite])
        .assert()
        .success();
    cargo_codspeed(&dir)
        .env("CODSPEED_ENV", "1")
        .env("CODSPEED_PROFILE_FOLDER", &profile_folder)
        .args([
            "run",
            "-m",
            "walltime",
            "--bench",
            suite,
            "--",
            "--exact",
            "sum_range",
        ])
        .args([
            "--sample-size",
            "10",
            "--warm-up-time",
            "0.05",
            "--measurement-time",
            "0.1",
        ])
        .assert()
        .success();

    let results_dir = profile_folder.join("results");
    let entries: Vec<_> = std::fs::read_dir(&results_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(entries.len(), 1, "expected one results file: {entries:?}");
    let results: serde_json::Value =
        serde_json::from_reader(std::fs::File::open(&entries[0]).unwrap()).unwrap();
    let benchmarks = results["benchmarks"].as_array().unwrap();
    assert_eq!(
        benchmarks.len(),
        1,
        "expected only `sum_range`: {benchmarks:?}"
    );
    let uri = benchmarks[0]["uri"].as_str().unwrap();
    assert!(
        uri.ends_with("benches/another_bencher_example.rs::sum_range"),
        "unexpected uri: {uri}"
    );
    assert!(benchmarks[0]["stats"]["rounds"].as_u64().unwrap() > 0);
    teardown(dir);
}
