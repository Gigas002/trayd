//! tray-tui's loop: [`run`] draws the screen, then waits for the terminal's input or the
//! daemon's news; a key that needs the daemon is sent through the [`Tray`] port. All are
//! given to it, so the tests run the real loop on a test terminal with fakes. [`input`]
//! is the real terminal's reader.

use std::future::Future;

use ratatui::Terminal;
use ratatui::backend::Backend;
use tokio::sync::mpsc::Receiver;
use trayd_app::protocol::MenuItem;

use crate::error::TuiError;
use crate::screens::tray::{Answer, Request, Step, TrayScreen, Update, view, view_model};

pub mod input;

#[cfg(test)]
mod tests;

/// The daemon, for what keys ask of it.
pub trait Tray {
    /// The menu of `app_id`, or its submenu at row `submenu_id`.
    fn get_menu(
        &mut self,
        app_id: &str,
        submenu_id: Option<u32>,
    ) -> impl Future<Output = Result<Vec<MenuItem>, TuiError>>;

    /// Activates row `item_id` of `app_id`, or with 0 the item itself.
    fn activate(
        &mut self,
        app_id: &str,
        item_id: u32,
    ) -> impl Future<Output = Result<(), TuiError>>;
}

/// What the loop runs on.
pub struct Ports<'a, B: Backend, T: Tray> {
    /// The terminal's input.
    pub input: Receiver<input::Input>,
    /// The daemon's news, from the subscription.
    pub updates: Receiver<Update>,
    /// The terminal drawn on.
    pub terminal: &'a mut Terminal<B>,
    /// The daemon.
    pub tray: &'a mut T,
}

/// Runs `screen` until the user quits or the input or the news stop.
///
/// # Errors
///
/// When the terminal can't be drawn on.
pub async fn run<B, T>(screen: &mut TrayScreen, ports: Ports<'_, B, T>) -> Result<(), TuiError>
where
    B: Backend,
    T: Tray,
    TuiError: From<B::Error>,
{
    let Ports {
        mut input,
        mut updates,
        terminal,
        tray,
    } = ports;

    loop {
        let vm = view_model::build(screen);
        terminal.draw(|f| view::draw(f, &vm))?;

        tokio::select! {
            event = input.recv() => {
                match event {
                    Some(input::Input::Key(key)) => match screen.key(key) {
                        Step::Quit => break,
                        Step::Continue => {}
                        Step::Ask(request) => {
                            let answer = ask(tray, &request).await;
                            screen.answered(request, answer);
                        }
                    },
                    Some(input::Input::Other) => {}
                    None => break,
                }
            }
            update = updates.recv() => {
                match update {
                    Some(update) => screen.apply_update(update),
                    None => break,
                }
            }
        }
    }
    Ok(())
}

/// Sends `request` to `tray`; a failure as its message.
async fn ask<T: Tray>(tray: &mut T, request: &Request) -> Result<Answer, String> {
    let answer = match request {
        Request::Menu { app_id, submenu } => tray
            .get_menu(app_id, submenu.as_ref().map(|(id, _)| *id))
            .await
            .map(Answer::Menu),
        Request::Activate {
            app_id, item_id, ..
        } => tray.activate(app_id, *item_id).await.map(|()| Answer::Done),
    };
    answer.map_err(|err| err.to_string())
}
