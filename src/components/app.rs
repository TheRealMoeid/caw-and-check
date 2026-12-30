//! The application's responsive play screen: header, interactive board, game
//! controls, side panel, footer and dialogs.

use caw_and_check_core::pieces::Color;
use leptos::prelude::*;

use super::coach_dock::CoachDock;
use super::dialogs::{AboutDialog, ConfirmDialog};
use super::game_controls::GameControls;
use super::player_strip::PlayerStrip;
use super::side_panel::SidePanel;
use super::top_bar::{MobileNav, TopBar};
use crate::board::ChessBoard;
use crate::play::PlayState;

/// Composes the responsive play screen and provides the shared play state.
#[component]
pub fn App() -> impl IntoView {
    provide_context(PlayState::new());
    let state = expect_context::<PlayState>();

    let practice_badge = move || {
        if state.is_unrated_practice() {
            "Unrated practice"
        } else {
            "Local practice"
        }
    };
    let badge_class = move || {
        if state.is_unrated_practice() {
            "preview-badge preview-badge--unrated"
        } else {
            "preview-badge"
        }
    };

    view! {
        <div class="app">
            <a class="skip-link" href="#main-content">"Skip to board"</a>
            <TopBar />
            <main class="page" id="main-content">
                <section class="stage" aria-labelledby="stage-title">
                    <header class="stage__header">
                        <div class="stage__eyebrows">
                            <span class="eyebrow">"Play"</span>
                            <span class=badge_class>{practice_badge}</span>
                        </div>
                        <h1 class="stage__title" id="stage-title">"Your move."</h1>
                        <p class="stage__lede">
                            "A two-sided local practice board with legal moves, promotions, check and draw rules, and read-only history review. No bot, clock or saved games yet."
                        </p>
                    </header>

                    <div class="board-stage">
                        <PlayerStrip side=Color::Black />
                        <ChessBoard />
                        <PlayerStrip side=Color::White />
                        <GameControls />
                    </div>

                    <CoachDock />
                </section>

                <SidePanel />
            </main>

            <footer class="site-footer">
                <p>
                    <span class="site-footer__brand">"Caw & Check"</span>
                    " · Rules & History milestone. Local play only — bots, lessons, coach dialogue and persistence are not implemented."
                </p>
                <p>
                    "Original code GPL-3.0-or-later. Chess artwork: Sahne Chess & Checkers Pieces by BarioIsCoding (MIT No Attribution)."
                </p>
            </footer>

            <MobileNav />
            <AboutDialog />
            <ConfirmDialog />
        </div>
    }
}
