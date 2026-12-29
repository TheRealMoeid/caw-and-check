//! Brand header, desktop navigation, local-play actions and mobile bottom nav.

use leptos::prelude::*;

use super::icons::Icon;
use crate::play::PlayState;

/// Renders the brand header, desktop navigation and local-practice actions.
#[component]
pub fn TopBar() -> impl IntoView {
    let state = expect_context::<PlayState>();

    view! {
        <header class="topbar">
            <div class="topbar__inner">
                <div class="brand" aria-label="Caw & Check">
                    <span class="brand__mark">
                        <img
                            src="assets/coach/rook-crow.svg"
                            alt=""
                            draggable="false"
                        />
                    </span>
                    <span class="brand__copy">
                        <span class="brand__name">
                            "Caw "
                            <span class="brand__amp">"&"</span>
                            " Check"
                        </span>
                        <span class="brand__tagline">"Learn the game. Outsmart the bird."</span>
                    </span>
                </div>

                <nav class="primary-nav" aria-label="Primary navigation">
                    <button
                        type="button"
                        class="nav-item"
                        disabled=true
                        title="Learn arrives in a later milestone"
                    >
                        <Icon name="learn" />
                        <span>"Learn"</span>
                    </button>
                    <button
                        type="button"
                        class="nav-item nav-item--active"
                        aria-current="page"
                    >
                        <Icon name="play" />
                        <span>"Play"</span>
                    </button>
                    <button
                        type="button"
                        class="nav-item"
                        disabled=true
                        title="Review desk arrives in a later milestone"
                    >
                        <Icon name="review" />
                        <span>"Review"</span>
                    </button>
                </nav>

                <div class="topbar__actions" aria-label="Local practice actions">
                    <button
                        type="button"
                        class="button button--ghost button--small topbar-action topbar-action--new"
                        disabled=move || !state.can_new_game()
                        title="Start a new local game"
                        on:click=move |_| state.request_new_game()
                    >
                        "New game"
                    </button>
                    <button
                        type="button"
                        class="button button--ghost button--small topbar-action"
                        aria-label="About Caw & Check and licenses"
                        on:click=move |_| state.open_about()
                    >
                        <span>"About"</span>
                        <span class="topbar-action__extra">" & licenses"</span>
                    </button>
                </div>
            </div>
        </header>
    }
}

/// Renders the fixed bottom navigation used on narrow screens.
#[component]
pub fn MobileNav() -> impl IntoView {
    view! {
        <nav class="mobile-nav" aria-label="Mobile navigation">
            <button
                type="button"
                class="mobile-nav__item"
                disabled=true
                title="Learn arrives in a later milestone"
            >
                <Icon name="learn" />
                <span>"Learn"</span>
            </button>
            <button
                type="button"
                class="mobile-nav__item mobile-nav__item--active"
                aria-current="page"
            >
                <Icon name="play" />
                <span>"Play"</span>
            </button>
            <button
                type="button"
                class="mobile-nav__item"
                disabled=true
                title="Review desk arrives in a later milestone"
            >
                <Icon name="review" />
                <span>"Review"</span>
            </button>
        </nav>
    }
}
