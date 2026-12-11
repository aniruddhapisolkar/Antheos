// SPDX-License-Identifier: GPL-3.0-only

//! Browser-owned password management. Web views never receive vault data.

use std::path::PathBuf;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use antheos_core::internal::InternalPage;
use antheos_ui::{FileDialogOptions, Latest, TextEdit, Tx, credentials::Credentials};
use zeroize::Zeroizing;

use super::AppState;
use store::{Job, Outcome};

#[cfg(target_os = "macos")]
mod apple;
mod store;

pub(crate) use store::{Account, Login};

pub(crate) const CATEGORY: &str = "settings-passwords";
const LOCK_AFTER: f64 = 120.0;
const HIDE_AFTER: f64 = 15.0;

pub(crate) struct Passwords {
    pub(crate) site: TextEdit,
    pub(crate) username: TextEdit,
    pub(crate) password: TextEdit,
    pub(crate) filter: TextEdit,
    pub(crate) revealed: TextEdit,
    pub(crate) rows: Option<Vec<Login>>,
    pub(crate) edit: Option<Account>,
    pub(crate) delete: Option<Account>,
    pub(crate) notice: &'static str,
    pub(crate) busy: bool,
    deadline: Option<f64>,
    reveal_until: Option<f64>,
    pending: Latest<Result<Outcome, &'static str>>,
    cancelled: Arc<AtomicBool>,
}

impl Default for Passwords {
    fn default() -> Self {
        Self {
            site: TextEdit::default(),
            username: TextEdit::default(),
            password: TextEdit::default().secure(),
            filter: TextEdit::default(),
            revealed: TextEdit::default().secure().revealed(true),
            rows: None,
            edit: None,
            delete: None,
            notice: "",
            busy: false,
            deadline: None,
            reveal_until: None,
            pending: Latest::default(),
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl Drop for Passwords {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

impl Passwords {
    pub(super) fn set_waker(&self, waker: antheos_ui::Waker) {
        self.pending.set_waker(waker);
    }

    fn hide_revealed(&mut self) {
        self.revealed.replace_text("");
        self.reveal_until = None;
    }

    pub(crate) fn reset_editor(&mut self) {
        self.site.replace_text("");
        self.username.replace_text("");
        self.password.replace_text("");
        self.edit = None;
    }

    fn lock(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        self.pending.cancel();
        self.deadline = None;
        self.rows = None;
        self.delete = None;
        self.notice = "";
        self.busy = false;
        self.filter.replace_text("");
        self.reset_editor();
        self.hide_revealed();
    }

    pub(crate) fn select(&mut self, account: Account) {
        self.notice = "";
        self.site.replace_text(&account.origin);
        self.username.replace_text(&account.username);
        self.password.replace_text("");
        self.edit = Some(account);
        self.hide_revealed();
    }
}

impl AppState {
    pub(crate) fn passwords_available(&self) -> bool {
        cfg!(target_os = "macos")
            && !self.browser.private
            && !antheos_ui::is_headless()
            && self.config_file.is_some()
    }

    fn in_password_settings(&self) -> bool {
        self.passwords_available()
            && self.page_category == Some(CATEGORY)
            && self.settings_search.text.trim().is_empty()
            && self
                .browser
                .active_tab()
                .is_some_and(|tab| tab.is_internal() && tab.url == InternalPage::Settings.address())
    }

    fn password_job(&mut self, job: Job, tx: &mut Tx) {
        if !self.in_password_settings() || self.passwords.busy {
            return;
        }
        if !matches!(job, Job::List) && self.passwords.rows.is_none() {
            return;
        }
        let Some(profile) = self.config_file.as_ref().and_then(|path| path.parent()) else {
            return;
        };
        let profile = profile.to_owned();
        let passwords = &mut self.passwords;
        passwords.notice = "";
        passwords.hide_revealed();
        passwords.busy = true;
        passwords.cancelled = Arc::new(AtomicBool::new(false));
        let cancelled = passwords.cancelled.clone();
        passwords
            .pending
            .request((profile, job, cancelled), |(profile, job, cancelled)| {
                execute(profile, job, &cancelled)
            });
        tx.animated();
    }

    pub(crate) fn unlock_passwords(&mut self, tx: &mut Tx) {
        self.password_job(Job::List, tx);
    }

    pub(crate) fn lock_passwords(&mut self) {
        self.passwords.lock();
    }

    pub(crate) fn save_password(&mut self, tx: &mut Tx) {
        if !self.in_password_settings() || self.passwords.busy || self.passwords.rows.is_none() {
            return;
        }
        let passwords = &mut self.passwords;
        match Account::new(&passwords.site.text, &passwords.username.text) {
            Ok(account) => {
                let original = passwords.edit.clone();
                let secret = Zeroizing::new(passwords.password.text.clone());
                passwords.password.replace_text("");
                self.password_job(Job::Save(original, account, secret), tx);
            }
            Err(error) => passwords.notice = error,
        }
    }

    pub(crate) fn generate_password(&mut self) {
        if self.in_password_settings() && !self.passwords.busy && self.passwords.rows.is_some() {
            match store::generate() {
                Ok(mut secret) => self
                    .passwords
                    .password
                    .replace_text(std::mem::take(&mut *secret)),
                Err(error) => self.passwords.notice = error,
            }
        }
    }

    pub(crate) fn reveal_password(&mut self, account: Account, tx: &mut Tx) {
        self.password_job(Job::Reveal(account), tx);
    }

    pub(crate) fn delete_password(&mut self, tx: &mut Tx) {
        if let Some(account) = self.passwords.delete.take() {
            self.password_job(Job::Delete(account), tx);
        }
    }

    pub(crate) fn password_file(&mut self, export: bool, tx: &mut Tx) {
        if !self.in_password_settings() || self.passwords.busy || self.passwords.rows.is_none() {
            return;
        }
        self.passwords.hide_revealed();
        let title = if export {
            "Export Passwords as Plain Text"
        } else {
            "Import Passwords"
        };
        let options = FileDialogOptions {
            title: title.to_owned(),
            ..Default::default()
        };
        if export {
            tx.save_file(options, |state: &mut AppState, result, tx| match result {
                Ok(Some(path)) => state.password_job(Job::Export(path), tx),
                Ok(None) => {}
                Err(_) => state.passwords.notice = "The export location could not be selected.",
            });
        } else {
            tx.open_file(options, |state: &mut AppState, result, tx| match result {
                Ok(Some(path)) => state.password_job(Job::Import(path), tx),
                Ok(None) => {}
                Err(_) => state.passwords.notice = "The import file could not be selected.",
            });
        }
    }

    pub(super) fn poll_passwords(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let passwords = &self.passwords;
        let in_use = passwords.rows.is_some() || passwords.busy;
        let expired = passwords.deadline.is_some_and(|deadline| clock >= deadline);
        if in_use && (!self.in_password_settings() || expired) {
            self.passwords.lock();
            return true;
        }
        let passwords = &mut self.passwords;
        let obscure = passwords
            .reveal_until
            .is_some_and(|until| clock >= until || self.window_active == Some(false));
        if obscure {
            passwords.hide_revealed();
        }
        let Some(result) = passwords.pending.take() else {
            return obscure;
        };
        passwords.busy = false;
        match result {
            Ok(outcome) => {
                passwords.rows = Some(outcome.rows);
                passwords.notice = outcome.message;
                passwords.deadline = Some(clock + LOCK_AFTER);
                tx.wake_after(Duration::from_secs_f64(LOCK_AFTER));
                if let Some(mut revealed) = outcome.revealed
                    && self.window_active != Some(false)
                {
                    passwords
                        .revealed
                        .replace_text(std::mem::take(&mut *revealed));
                    passwords.reveal_until = Some(clock + HIDE_AFTER);
                    tx.wake_after(Duration::from_secs_f64(HIDE_AFTER));
                }
                if outcome.message == "Login saved." {
                    passwords.reset_editor();
                }
            }
            Err(error) => passwords.notice = error,
        }
        true
    }
}

fn execute(profile: PathBuf, job: Job, cancelled: &AtomicBool) -> Result<Outcome, &'static str> {
    let reason = match &job {
        Job::List => "Unlock Antheos passwords",
        Job::Save(..) => "Save a login in Antheos",
        Job::Delete(_) => "Remove a login from Antheos",
        Job::Reveal(_) => "Reveal a saved password",
        Job::Import(_) => "Import logins into Antheos",
        Job::Export(_) => "Export saved logins as a plain-text file",
    };
    if !authenticate(reason, cancelled) {
        return Err("Device-owner authentication was cancelled or unavailable.");
    }
    let store = Credentials::system();
    if !store.is_persistent() {
        return Err("The system Keychain is unavailable.");
    }
    store::apply(&store, &profile, job, cancelled)
}

#[cfg(target_os = "macos")]
use apple::authenticate;

#[cfg(not(target_os = "macos"))]
fn authenticate(_: &str, _: &AtomicBool) -> bool {
    false
}
