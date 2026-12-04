// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder that belongs to one test.

use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

/// The number of the next folder, so that each has a name of its own.
static FOLDERS_MADE: AtomicU32 = AtomicU32::new(0);

/// A new, empty folder. When it's dropped, it's deleted along with everything in it.
pub(crate) struct ScratchFolder {
    path: PathBuf,
}

impl ScratchFolder {
    /// If a folder with that name is already there (one left over from an earlier run, for
    /// example), takes the next number.
    pub(crate) fn new() -> Self {
        loop {
            let number = FOLDERS_MADE.fetch_add(1, Ordering::Relaxed);
            let name = format!("pocillator-{}-{number}", std::process::id());
            let path = std::env::temp_dir().join(name);
            match fs::create_dir(&path) {
                Ok(()) => return Self { path },
                Err(cause) if cause.kind() == io::ErrorKind::AlreadyExists => {}
                Err(cause) => panic!("the folder cannot be made: {cause}"),
            }
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the file `name`, and makes the folders it sits in.
    pub(crate) fn write(&self, name: &str, bytes: impl AsRef<[u8]>) {
        let path = self.path.join(name);
        let folder = path.parent().expect("a file is in a folder");
        fs::create_dir_all(folder).expect("the file's folder can be made");
        fs::write(path, bytes).expect("the file can be written");
    }
}

impl Drop for ScratchFolder {
    fn drop(&mut self) {
        let _removed = fs::remove_dir_all(&self.path);
    }
}
