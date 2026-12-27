// Keep this in its own test binary: the working directory is process-wide.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use sibling::Error;
use sibling::factory::{Config, DirsFactory};
use std::{env, fs, path::Path};

#[test]
fn missing_file_with_a_removed_working_directory() {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Error)
        .is_test(true)
        .init();

    let dir = env::temp_dir().join(format!("sibling-cwd-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    env::set_current_dir(&dir).unwrap();
    fs::remove_dir(&dir).unwrap();
    assert!(env::current_dir().is_err());

    let file = Path::new("absent.txt");
    let err = DirsFactory::create_from_file(file, &Config::new(".", false))
        .expect_err("expected a missing-file error");
    assert!(matches!(err, Error::NotFound(path) if path == file));
}
