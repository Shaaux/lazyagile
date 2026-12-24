use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

use keyring_core::{CredentialStore, mock};

use crate::computer::Computer;

pub struct TestFolder(pub PathBuf);

impl TestFolder {
    pub fn new() -> Self {
        static NUMBER: AtomicU32 = AtomicU32::new(0);
        let number = NUMBER.fetch_add(1, Ordering::Relaxed);
        let name = format!("lazyagile-test-{}-{number}", process::id());
        Self(env::temp_dir().join(name))
    }

    pub fn computer(&self, has_keychain: bool) -> Computer {
        let store = has_keychain.then(|| mock::Store::new().unwrap() as Arc<CredentialStore>);
        Computer::with_folder_and_keychain(Some(self.0.clone()), store)
    }
}

impl Drop for TestFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).ok();
    }
}
