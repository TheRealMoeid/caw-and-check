//! The application's responsive visual shell: header, navigation, content
//! regions and footer. Game controls are intentionally deferred.

use leptos::prelude::*;

use super::coach_dock::CoachDock;
use super::side_panel::SidePanel;
use super::top_bar::{MobileNav, TopBar};
use crate::board::BoardPreview;

/// Composes the responsive play-screen shell: top bar, stage, side panel and footer.
#[component]
pub fn App() -> impl IntoView {
    view! {
        <div class="app">
            <a class="skip-link" href="#main-content">"Skip to board"</a>
            <TopBar />
            <main class="page" id="main-content">
                <section class="stage" aria-labelledby="stage-title">
                    <header class="stage__header">
                        <div class="stage__eyebrows">
                            <span class="eyebrow">"Play"</span>
                            <span class="preview-badge">"Foundation preview"</span>
                        </div>
                        <h1 class="stage__title" id="stage-title">"Your move."</h1>
                        <p class="stage__lede">
                            "The board is set, the pieces are sharp, and Rook is already forming opinions about your opening."
                        </p>
                    </header>

                    <div class="board-stage">
                        <div class="player-strip player-strip--opponent">
                            <div class="player-chip">
                                <span class="player-chip__avatar player-chip__avatar--coach">
                                    <img
                                        src="assets/coach/rook-crow.svg"
                                        alt=""
                                        draggable="false"
                                    />
                                </span>
                                <span class="player-chip__copy">
                                    <span class="player-chip__name">"Rook"</span>
                                    <span class="player-chip__meta">"Resident crow · coach"</span>
                                </span>
                            </div>
                            <span class="rating-badge" title="Example rating for the visual preview">
                                "800"
                            </span>
                        </div>

                        <BoardPreview />

                        <div class="player-strip player-strip--you">
                            <div class="player-chip">
                                <span class="player-chip__avatar player-chip__avatar--user">
                                    <crate::components::icons::Icon name="user" />
                                </span>
                                <span class="player-chip__copy">
                                    <span class="player-chip__name">"You"</span>
                                    <span class="player-chip__meta">"White · ready when you are"</span>
                                </span>
                            </div>
                            <span class="rating-badge rating-badge--muted" title="Player rating is not active in the preview">
                                "Unrated"
                            </span>
                        </div>
                    </div>

                    <CoachDock />
                </section>

                <SidePanel />
            </main>

            <footer class="site-footer">
                <p>
                    <span class="site-footer__brand">"Caw & Check"</span>
                    " · Foundation preview. This is the visual shell; game logic arrives in the next milestone."
                </p>
                <p>
                    "Chess artwork: Sahne Chess & Checkers Pieces by BarioIsCoding (MIT No Attribution)."
                </p>
            </footer>

            <MobileNav />
        </div>
    }
}
