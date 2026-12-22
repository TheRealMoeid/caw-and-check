//! The coach's speech card under the board. This is a static character
//! introduction for the shell; dialogue events arrive in a later milestone.

use leptos::prelude::*;

/// Shows Rook's static introduction card under the board.
#[component]
pub fn CoachDock() -> impl IntoView {
    view! {
        <section class="coach-dock" aria-label="Coach introduction">
            <div class="coach-dock__portrait">
                <span class="coach-dock__halo" aria-hidden="true"></span>
                <img
                    class="coach-dock__art"
                    src="assets/coach/rook-crow.svg"
                    alt="Rook, an original theatrical crow coach wearing a teal jacket and coral bow tie."
                    draggable="false"
                />
            </div>

            <div class="coach-dock__bubble">
                <p class="coach-dock__nameline">
                    <span class="coach-dock__name">"Rook"</span>
                    <span class="coach-dock__role">"your coach · one bird, every level"</span>
                </p>
                <p class="coach-dock__quote">
                    "“Ah, a fresh board. Go on, then — I’ll try not to ruffle your feathers before move one.”"
                </p>
                <p class="coach-dock__meta">
                    "Shell preview: interactive lessons, real games and Rook’s full vocabulary arrive next."
                </p>
            </div>
        </section>
    }
}
