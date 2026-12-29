//! Rook's static character card under the board. This milestone has no coach
//! dialogue engine; the card is honest about what is present.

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
                    <span class="coach-dock__role">"your coach · waiting in the wings"</span>
                </p>
                <p class="coach-dock__quote">
                    "“Fresh board, real rules. Play both sides if you like — I’ll keep my beak shut until the lesson bell rings.”"
                </p>
                <p class="coach-dock__meta">
                    "Rules & History milestone: local two-sided play and read-only review. Coach dialogue, lessons and bots arrive later."
                </p>
            </div>
        </section>
    }
}
