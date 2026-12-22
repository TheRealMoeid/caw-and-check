//! Brand header, desktop navigation, preview stats and mobile bottom nav.

use leptos::prelude::*;

use super::icons::Icon;

/// Renders the brand header, desktop navigation and placeholder player stats.
#[component]
pub fn TopBar() -> impl IntoView {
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
                        title="Review arrives in a later milestone"
                    >
                        <Icon name="review" />
                        <span>"Review"</span>
                    </button>
                </nav>

                <div class="topbar__stats" aria-label="Example player summary">
                    <div class="stat-chip stat-chip--streak" title="Daily streak (preview)">
                        <span class="stat-chip__icon">
                            <Icon name="flame" />
                        </span>
                        <span class="stat-chip__copy">
                            <span class="stat-chip__value">"0"</span>
                            <span class="stat-chip__label">"day streak"</span>
                        </span>
                    </div>
                    <div class="stat-chip stat-chip--xp" title="Experience points (preview)">
                        <span class="stat-chip__icon">
                            <Icon name="bolt" />
                        </span>
                        <span class="stat-chip__copy">
                            <span class="stat-chip__value">"0"</span>
                            <span class="stat-chip__label">"XP"</span>
                        </span>
                    </div>
                    <div class="stat-chip stat-chip--rating" title="Player rating (preview)">
                        <span class="stat-chip__icon">
                            <Icon name="medal" />
                        </span>
                        <span class="stat-chip__copy">
                            <span class="stat-chip__value">"Unrated"</span>
                            <span class="stat-chip__label">"coach rating"</span>
                        </span>
                    </div>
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
                title="Review arrives in a later milestone"
            >
                <Icon name="review" />
                <span>"Review"</span>
            </button>
        </nav>
    }
}
