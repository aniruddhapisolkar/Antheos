// SPDX-License-Identifier: GPL-3.0-only

//! Versioned vault records. The whole document lives inside one platform credential.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use antheos_core::permissions::PermissionStore;
use antheos_ui::credentials::Credentials;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, Zeroizing};

const VERSION: u32 = 1;
const MAX_RECORDS: usize = 500;
const MAX_BYTES: usize = 512 * 1024;
const MAX_ORIGIN: usize = 512;
const MAX_USERNAME: usize = 512;
const MAX_PASSWORD: usize = 4096;
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Account {
    pub(crate) origin: String,
    pub(crate) username: String,
}

impl Account {
    pub(super) fn new(site: &str, username: &str) -> Result<Self> {
        if site.len() > MAX_ORIGIN
            || !site.trim().starts_with("https://")
            || site.chars().any(char::is_control)
        {
            return Err("Enter an HTTPS website address.");
        }
        let Some(origin) = PermissionStore::origin(site) else {
            return Err("Enter an HTTPS website address.");
        };
        let username = username.trim();
        if username.len() > MAX_USERNAME || username.chars().any(char::is_control) {
            return Err("Enter a valid username.");
        }
        Ok(Self {
            origin,
            username: username.to_owned(),
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct Secret(String);

impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    account: Account,
    password: Secret,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Vault {
    version: u32,
    entries: Vec<Record>,
}

impl Default for Vault {
    fn default() -> Self {
        Self {
            version: VERSION,
            entries: Vec::new(),
        }
    }
}

impl Vault {
    fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_BYTES {
            return Err("The vault exceeds its size limit.");
        }
        let mut vault: Self =
            serde_json::from_slice(bytes).map_err(|_| "The vault file is invalid.")?;
        if vault.version != VERSION || vault.entries.len() > MAX_RECORDS {
            return Err("The vault version or size is unsupported.");
        }
        let mut accounts = BTreeSet::new();
        for record in &mut vault.entries {
            let account = Account::new(&record.account.origin, &record.account.username)?;
            if !valid_password(&record.password.0) || !accounts.insert(account.clone()) {
                return Err("The vault contains an invalid or duplicate login.");
            }
            record.account = account;
        }
        Ok(vault)
    }

    fn encode(&self) -> Result<Zeroizing<Vec<u8>>> {
        let mut bytes = Zeroizing::new(Vec::new());
        serde_json::to_writer(&mut *bytes, self).map_err(|_| "The vault could not be encoded.")?;
        if bytes.len() > MAX_BYTES {
            return Err("The vault exceeds its size limit.");
        }
        Ok(bytes)
    }

    fn account_position(&self, account: &Account) -> Option<usize> {
        self.entries
            .iter()
            .position(|record| record.account == *account)
    }

    fn rows(&self) -> Vec<Login> {
        let mut counts = BTreeMap::new();
        for record in &self.entries {
            *counts.entry(record.password.0.as_str()).or_insert(0) += 1;
        }
        let mut rows: Vec<_> = self
            .entries
            .iter()
            .map(|record| Login {
                account: record.account.clone(),
                reused: counts[record.password.0.as_str()] > 1,
            })
            .collect();
        rows.sort_by(|left, right| left.account.cmp(&right.account));
        rows
    }

    fn save(
        &mut self,
        original: Option<&Account>,
        account: Account,
        mut password: Zeroizing<String>,
    ) -> Result<()> {
        if !valid_password(&password) {
            return Err("Enter a nonempty password without line breaks.");
        }
        let position = original
            .map(|identity| {
                self.account_position(identity)
                    .ok_or("This login no longer exists.")
            })
            .transpose()?;
        if let Some(existing) = self.account_position(&account)
            && Some(existing) != position
        {
            return Err("A login for that website and username already exists.");
        }
        let record = Record {
            account,
            password: Secret(std::mem::take(&mut *password)),
        };
        if let Some(position) = position {
            self.entries[position] = record;
        } else {
            if self.entries.len() >= MAX_RECORDS {
                return Err("The vault is full.");
            }
            self.entries.push(record);
        }
        Ok(())
    }

    fn merge(&mut self, imported: Self) -> Result<()> {
        for entry in imported.entries {
            if self.account_position(&entry.account).is_some() {
                return Err("The import contains a login already present in the vault.");
            }
            self.entries.push(entry);
        }
        if self.entries.len() > MAX_RECORDS {
            return Err("The vault would exceed its record limit.");
        }
        Ok(())
    }
}

fn valid_password(password: &str) -> bool {
    !password.is_empty() && password.len() <= MAX_PASSWORD && !password.contains(['\r', '\n', '\0'])
}

pub(super) fn generate() -> Result<Zeroizing<String>> {
    let mut random = Zeroizing::new([0_u8; 24]);
    getrandom::fill(random.as_mut()).map_err(|_| "System randomness is unavailable.")?;
    Ok(Zeroizing::new(
        random
            .iter()
            .map(|byte| char::from(ALPHABET[usize::from(byte & 63)]))
            .collect(),
    ))
}

pub(crate) struct Login {
    pub(crate) account: Account,
    pub(crate) reused: bool,
}

pub(super) enum Job {
    List,
    Save(Option<Account>, Account, Zeroizing<String>),
    Delete(Account),
    Reveal(Account),
    Import(std::path::PathBuf),
    Export(std::path::PathBuf),
}

pub(super) struct Outcome {
    pub(super) rows: Vec<Login>,
    pub(super) revealed: Option<Zeroizing<String>>,
    pub(super) message: &'static str,
}

pub(super) fn apply(
    store: &Credentials,
    profile: &Path,
    job: Job,
    cancelled: &AtomicBool,
) -> Result<Outcome> {
    let profile = profile
        .canonicalize()
        .map_err(|_| "The browser profile is unavailable.")?;
    let identity = blake3::hash(profile.as_os_str().as_encoded_bytes());
    let service = format!("io.github.aniruddhapisolkar.Antheos.passwords.v1.{identity}");
    let _lock = lock_profile(&profile)?;
    if cancelled.load(Ordering::Acquire) {
        return Err("The vault was locked.");
    }
    let credential = store
        .read(&service)
        .map_err(|_| "The Keychain vault could not be read.")?;
    let mut vault = match credential {
        Some(ref item) => Vault::parse(item.secret())?,
        None => Vault::default(),
    };
    let mut revealed = None;
    let mut dirty = false;
    let message = match job {
        Job::List => "",
        Job::Save(original, account, password) => {
            vault.save(original.as_ref(), account, password)?;
            dirty = true;
            "Login saved."
        }
        Job::Delete(account) => {
            let position = vault
                .account_position(&account)
                .ok_or("This login no longer exists.")?;
            vault.entries.remove(position);
            dirty = true;
            "Login removed."
        }
        Job::Reveal(account) => {
            let position = vault
                .account_position(&account)
                .ok_or("This login no longer exists.")?;
            revealed = Some(Zeroizing::new(vault.entries[position].password.0.clone()));
            ""
        }
        Job::Import(path) => {
            let mut bytes = Zeroizing::new(Vec::new());
            let mut options = OpenOptions::new();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NONBLOCK);
            }
            let file = options
                .open(path)
                .map_err(|_| "The import file could not be opened.")?;
            if !file
                .metadata()
                .map_err(|_| "The import file could not be inspected.")?
                .is_file()
            {
                return Err("Select a regular vault export file.");
            }
            file.take((MAX_BYTES + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| "The import file could not be read.")?;
            vault.merge(Vault::parse(&bytes)?)?;
            dirty = true;
            "Logins imported."
        }
        Job::Export(path) => {
            if cancelled.load(Ordering::Acquire) {
                return Err("The vault was locked.");
            }
            export(&path, &vault.encode()?)?;
            "Vault exported."
        }
    };
    if dirty {
        let data = vault.encode()?;
        if cancelled.load(Ordering::Acquire) {
            return Err("The vault was locked.");
        }
        store
            .write(&service, "Antheos passwords", &data)
            .map_err(|_| "The Keychain vault could not be saved.")?;
    }
    Ok(Outcome {
        rows: vault.rows(),
        revealed,
        message,
    })
}

fn lock_profile(profile: &Path) -> Result<File> {
    let mut options = OpenOptions::new();
    options.create(true).read(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let lock = options
        .open(profile.join("password-vault.lock"))
        .map_err(|_| "The vault lock could not be opened.")?;
    if !lock
        .metadata()
        .map_err(|_| "The vault lock could not be inspected.")?
        .is_file()
    {
        return Err("The vault lock is unavailable.");
    }
    lock.try_lock()
        .map_err(|_| "The vault is busy in another window or process.")?;
    Ok(lock)
}

fn export(path: &Path, data: &[u8]) -> Result<()> {
    let directory = path.parent().ok_or("Choose an export folder.")?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)
        .map_err(|_| "The export could not be created.")?;
    temporary
        .write_all(data)
        .and_then(|()| temporary.as_file().sync_all())
        .map_err(|_| "The export could not be written.")?;
    temporary
        .persist_noclobber(path)
        .map_err(|_| "The export could not be saved. Choose a new filename.")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(site: &str) -> Account {
        Account::new(site, "test-user").unwrap()
    }

    fn save(account: Account, password: &str) -> Job {
        Job::Save(None, account, Zeroizing::new(password.to_owned()))
    }

    #[test]
    fn private_export_is_exclusive_and_duplicate_import_keeps_the_vault_intact() {
        let profile = tempfile::tempdir().unwrap();
        let store = Credentials::memory();
        let cancelled = AtomicBool::new(false);
        let perform = |job| apply(&store, profile.path(), job, &cancelled);
        let first = account("https://one.example");
        let second = account("https://two.example");
        let path = profile.path().join("export.json");

        assert!(perform(save(first.clone(), "fictional-shared-password")).is_ok());
        assert!(perform(save(second.clone(), "fictional-shared-password")).is_ok());
        let rows = perform(Job::List).ok().unwrap().rows;
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| row.reused));
        assert!(perform(Job::Export(path.clone())).is_ok());
        let exported = std::fs::read(&path).unwrap();
        assert!(perform(Job::Export(path.clone())).is_err());
        assert!(perform(Job::Import(path.clone())).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), exported);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        assert!(perform(Job::Delete(second)).is_ok());
        let current = perform(Job::Reveal(first)).ok().unwrap();
        assert_eq!(
            &**current.revealed.as_ref().unwrap(),
            "fictional-shared-password"
        );
        assert!(!current.rows[0].reused);
    }

    #[test]
    fn cancelled_writes_and_failed_edits_preserve_existing_entries() {
        let profile = tempfile::tempdir().unwrap();
        let store = Credentials::memory();
        let cancelled = AtomicBool::new(false);
        let first = account("https://one.example");
        let second = account("https://two.example");
        let perform = |job| apply(&store, profile.path(), job, &cancelled);

        assert!(perform(save(first.clone(), "fictional-first")).is_ok());
        assert!(perform(save(second.clone(), "fictional-second")).is_ok());
        assert!(
            perform(Job::Save(
                Some(first.clone()),
                second,
                Zeroizing::new("fictional-new".to_owned()),
            ))
            .is_err()
        );
        cancelled.store(true, Ordering::Release);
        assert!(perform(Job::Delete(first.clone())).is_err());
        cancelled.store(false, Ordering::Release);
        let current = perform(Job::Reveal(first)).ok().unwrap();
        assert_eq!(&**current.revealed.as_ref().unwrap(), "fictional-first");
        assert_eq!(current.rows.len(), 2);
    }

    #[test]
    fn password_generation_uses_the_full_url_safe_alphabet() {
        let password = generate().unwrap();
        assert_eq!(password.len(), 24);
        assert!(password.bytes().all(|byte| ALPHABET.contains(&byte)));
        assert!(Account::new("http://example.test", "user").is_err());
    }
}
