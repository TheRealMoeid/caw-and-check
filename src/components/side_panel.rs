//! The right-hand side column: the provided analysis image and the
//! placeholder for the future interactive move list.

use leptos::prelude::*;

use super::icons::Icon;

/// Renders the analysis image panel and the disabled move-history preview.
#[component]
pub fn SidePanel() -> impl IntoView {
    view! {
        <aside class="side-column" aria-label="Analysis side panel">
            <section class="panel analysis-panel" aria-labelledby="analysis-title">
                <header class="panel__header">
                    <div>
                        <p class="panel__eyebrow">"Review desk"</p>
                        <h2 class="panel__title" id="analysis-title">"The analysis desk"</h2>
                    </div>
                    <span class="panel__pill">
                        <Icon name="image" />
                        "Provided"
                    </span>
                </header>

                <figure class="analysis-figure">
                    <img
                        class="analysis-figure__image"
                        src="assets/Untitled.png"
                        alt="Untitled.png: a dark chess analysis interface showing a move list with Moves, Info and Openings tabs."
                        width="517"
                        height="609"
                        draggable="false"
                    />
                    <figcaption class="analysis-figure__caption">
                        "Shown in full beside the board. Your live move list will sit below it."
                    </figcaption>
                </figure>
            </section>

            <section class="panel moves-panel" aria-labelledby="moves-title">
                <header class="panel__header">
                    <div>
                        <p class="panel__eyebrow">"Game history"</p>
                        <h2 class="panel__title" id="moves-title">"Moves"</h2>
                    </div>
                    <span class="panel__pill panel__pill--quiet">"0 moves"</span>
                </header>

                <div class="moves-empty">
                    <span class="moves-empty__icon">
                        <Icon name="moves" />
                    </span>
                    <div>
                        <p class="moves-empty__title">"No moves on the board yet."</p>
                        <p class="moves-empty__text">
                            "The interactive move list and rewind controls will live here, separate from the live game state."
                        </p>
                    </div>
                </div>

                <div class="replay-preview" aria-label="Replay controls preview">
                    <div class="replay-preview__buttons">
                        <button type="button" class="icon-button" disabled=true title="Jump to start (coming soon)">
                            <Icon name="first" />
                        </button>
                        <button type="button" class="icon-button" disabled=true title="Previous move (coming soon)">
                            <Icon name="prev" />
                        </button>
                        <button type="button" class="icon-button" disabled=true title="Next move (coming soon)">
                            <Icon name="next" />
                        </button>
                        <button type="button" class="icon-button" disabled=true title="Jump to end (coming soon)">
                            <Icon name="last" />
                        </button>
                    </div>
                    <span class="replay-preview__note">
                        <Icon name="lock" />
                        "Replay soon"
                    </span>
                </div>
            </section>
        </aside>
    }
}
