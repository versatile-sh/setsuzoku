//! Runs on the files of corpus/corpus.tsv, after ./corpus/fetch.sh got them: cargo test --release -- --ignored

mod common;

use std::path::Path;

use common::{run, shortened};

fn files(end: &str) -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus/files");
    let mut all: Vec<(String, String)> = std::fs::read_dir(folder)
        .expect("run ./corpus/fetch.sh first")
        .map(|entry| entry.expect("a file").path())
        .filter(|path| path.extension().is_some_and(|e| e == end))
        .map(|path| (path.display().to_string(), std::fs::read_to_string(&path).expect("text")))
        .collect();
    all.sort();
    all
}

#[test]
#[ignore = "needs the fetched files"]
fn every_json_file_comes_back() {
    let all = files("json");
    assert!(all.len() >= 15);
    for (name, json) in all {
        let short = shortened(&["json"], &json);
        let back = run(&["json", "--back"], short.as_bytes()).stdout;
        let again = run(&["json"], &back).stdout;
        assert!(again == short.as_bytes(), "{name}");
    }
}
