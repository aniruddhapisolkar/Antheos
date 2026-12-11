// SPDX-License-Identifier: GPL-3.0-only

use antheos_ui::tok::{space, type_};
use antheos_ui::{El, TextEdit, Tx, col, row, text, text_input};
use antheos_ui_kit::{Button, ButtonVariant};

use crate::app::{AppState, passwords::Login};
use crate::ui::internal::PageContext;

use super::section;

pub(super) fn sections(cx: &mut PageContext) -> Vec<El> {
    let state = cx.state;
    let vault = &state.passwords;
    if !state.passwords_available() {
        return vec![section(
            "Passwords",
            cx.theme,
            [copy(
                cx,
                "The Keychain vault is available in ordinary macOS windows.",
            )],
        )];
    }
    let Some(logins) = vault.rows.as_ref() else {
        return vec![section(
            "Passwords",
            cx.theme,
            [
                copy(cx, "Saved logins are stored locally in the macOS Keychain."),
                button(cx, "Unlock passwords", AppState::unlock_passwords),
                status(cx),
            ],
        )];
    };

    let editor = section(
        if vault.edit.is_some() {
            "Edit login"
        } else {
            "Add login"
        },
        cx.theme,
        [
            field(cx, &vault.site, "password-site", "HTTPS website", |app| {
                &mut app.passwords.site
            }),
            field(
                cx,
                &vault.username,
                "password-username",
                "Username",
                |app| &mut app.passwords.username,
            ),
            field(cx, &vault.password, "password-secret", "Password", |app| {
                &mut app.passwords.password
            }),
            row()
                .gap(space::S2)
                .child(button(cx, "Save login", AppState::save_password))
                .child(button(cx, "Generate", |app, _| app.generate_password()))
                .child(button(cx, "Clear", |app, _| app.passwords.reset_editor())),
            status(cx),
        ],
    );

    let filter = vault.filter.text.trim().to_lowercase();
    let list = section(
        "Saved logins",
        cx.theme,
        [
            field(
                cx,
                &vault.filter,
                "password-filter",
                "Find a login",
                |app| &mut app.passwords.filter,
            ),
            col().gap(space::S2).children(
                logins
                    .iter()
                    .enumerate()
                    .filter(|(_, login)| {
                        login.account.origin.contains(&filter)
                            || login.account.username.to_lowercase().contains(&filter)
                    })
                    .map(|(index, login)| {
                        login_row(cx, login).key(format!("password-login-{index}"))
                    }),
            ),
        ],
    );
    let files = section(
        "Import and export",
        cx.theme,
        [
            copy(
                cx,
                "Vault exports contain readable passwords. Keep them in a protected location.",
            ),
            row()
                .gap(space::S2)
                .child(button(cx, "Import JSON…", |app, tx| {
                    app.password_file(false, tx)
                }))
                .child(button(cx, "Export JSON…", |app, tx| {
                    app.password_file(true, tx)
                }))
                .child(button(cx, "Lock vault", |app, _| app.lock_passwords())),
        ],
    );
    let mut sections = vec![editor, list, files];
    if !vault.revealed.text.is_empty() {
        sections.insert(
            0,
            section(
                "Revealed password",
                cx.theme,
                [text_input(&vault.revealed, type_::BODY)
                    .key("password-revealed")
                    .label("Revealed password")
                    .single_line()
                    .read_only(true)
                    .color(cx.theme.text)],
            ),
        );
    }
    if let Some(login) = &vault.delete {
        sections.insert(
            0,
            section(
                "Remove saved login?",
                cx.theme,
                [
                    copy(cx, &format!("{}  {}", login.origin, login.username)),
                    row()
                        .gap(space::S2)
                        .child(button(cx, "Remove login", AppState::delete_password))
                        .child(button(cx, "Cancel", |app, _| app.passwords.delete = None)),
                ],
            ),
        );
    }
    sections
}

fn field(
    cx: &PageContext,
    value: &TextEdit,
    key: &'static str,
    label: &'static str,
    edit: fn(&mut AppState) -> &mut TextEdit,
) -> El {
    col().gap(space::S1).child(copy(cx, label)).child(
        text_input(value, type_::BODY)
            .key(key)
            .label(label)
            .single_line()
            .read_only(cx.state.passwords.busy)
            .on_edit(edit)
            .color(cx.theme.text)
            .caret(cx.theme.text, cx.theme.selection)
            .w_full()
            .h(32.0)
            .px(space::S2)
            .fill(cx.theme.address_field)
            .border(1.0, cx.theme.control_border)
            .radius(6.0),
    )
}

fn login_row(cx: &PageContext, login: &Login) -> El {
    let reveal = login.account.clone();
    let edit = login.account.clone();
    let delete = login.account.clone();
    let detail = match (login.account.username.is_empty(), login.reused) {
        (true, true) => "Reused password".to_owned(),
        (false, true) => format!("{} · Reused password", login.account.username),
        _ => login.account.username.clone(),
    };
    col()
        .gap(space::S1)
        .child(text(&login.account.origin).color(cx.theme.text).wrap())
        .children((!detail.is_empty()).then(|| copy(cx, &detail)))
        .child(
            row()
                .gap(space::S2)
                .child(button(cx, "Reveal", move |app, tx| {
                    app.reveal_password(reveal.clone(), tx)
                }))
                .child(button(cx, "Edit", move |app, _| {
                    app.passwords.select(edit.clone())
                }))
                .child(button(cx, "Remove…", move |app, _| {
                    app.passwords.delete = Some(delete.clone())
                })),
        )
}

fn status(cx: &PageContext) -> El {
    let vault = &cx.state.passwords;
    let status = if vault.busy {
        "Waiting for authentication or the Keychain…"
    } else {
        vault.notice
    };
    copy(cx, status).role("status")
}

fn copy(cx: &PageContext, value: &str) -> El {
    text(value)
        .font(type_::BODY)
        .color(cx.theme.text_muted)
        .wrap()
}

fn button(cx: &PageContext, label: &str, action: impl Fn(&mut AppState, &mut Tx) + 'static) -> El {
    Button::new(label)
        .variant(ButtonVariant::Neutral)
        .disabled(cx.state.passwords.busy)
        .on_press_tx(action)
        .build(&cx.kit)
}
