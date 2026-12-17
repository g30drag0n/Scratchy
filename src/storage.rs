//! Loads and saves the scratchpad text file.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// `%APPDATA%\Scratchy\scratch.txt`, or `None` if `APPDATA` isn't set.
pub fn default_path() -> Option<PathBuf> {
    let app_data = env::var_os("APPDATA")?;
    Some(PathBuf::from(app_data).join("Scratchy").join("scratch.txt"))
}

/// Reads the scratchpad. A missing file is an empty pad, not an error.
pub fn load(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        result => result,
    }
}

/// Writes to a temp file and renames it, so a crash can't leave a half-written pad.
pub fn save(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("tmp");
    fs::write(&temp, text)?;
    fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A per-test directory that is removed on drop, even if the test panics.
    struct TestDir(PathBuf);

    impl TestDir {
        fn new(name: &str) -> Self {
            let dir = env::temp_dir().join(format!("scratchy-{}-{name}", std::process::id()));
            Self(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("scratch.txt")
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn missing_file_loads_as_empty() {
        let dir = TestDir::new("missing");
        assert_eq!(load(&dir.file()).unwrap(), "");
    }

    #[test]
    fn save_creates_the_folder_overwrites_and_round_trips() {
        let dir = TestDir::new("round-trip");
        save(&dir.file(), "first").unwrap();
        save(&dir.file(), "second\nlïne").unwrap();
        assert_eq!(load(&dir.file()).unwrap(), "second\nlïne");
    }

    #[test]
    fn unreadable_text_is_an_error() {
        let dir = TestDir::new("invalid");
        fs::create_dir_all(&dir.0).unwrap();
        fs::write(dir.file(), [0xff, 0xfe, 0x00]).unwrap();
        assert!(load(&dir.file()).is_err());
    }
}
