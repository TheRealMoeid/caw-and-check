//! Small inline interface icons. These are general UI glyphs, not chess pieces.

use leptos::prelude::*;

const ICON_LEARN: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M12 6.6C10.3 5.2 8 4.5 4 4.5v13.2c4 0 6.3.7 8 2.1 1.7-1.4 4-2.1 8-2.1V4.5c-4 0-6.3.7-8 2.1Z"/><path d="M12 6.6v13.2"/></svg>"##;

const ICON_PLAY: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8.6"/><path d="m10 8.4 5.2 3.6-5.2 3.6Z" fill="currentColor" stroke="none"/></svg>"##;

const ICON_REVIEW: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M3.4 12a8.6 8.6 0 1 0 2.8-6.4L3.4 8.2"/><path d="M3.4 3.4v4.8h4.8"/><path d="M12 7.4v5l3.1 1.9"/></svg>"##;

const ICON_FLAME: &str = r##"<svg viewBox="0 0 24 24" fill="currentColor"><path d="M13.2 2.7c.5 2.9-1.4 4.2-2.5 6-1 1.5-.3 2.8-.3 2.8s-1.8-.5-2.4-2.2c-1.5 1.8-2.4 3.8-2.4 5.5a6.7 6.7 0 0 0 13.4 0c0-4-2.5-6.3-3.5-8.3-.4 1.6-1.3 2.3-1.3 2.3s1.1-3.7-.9-6.1Z"/><path d="M11.8 14.2c-1.2 1.3-1.8 2.4-1.8 3.4a2.4 2.4 0 0 0 4.8 0c0-1.6-.7-2.8-1.5-4-.2.8-.8 1.1-.8 1.1s.2-1.1-.7-2.1Z" fill="#FFE08A"/></svg>"##;

const ICON_BOLT: &str = r##"<svg viewBox="0 0 24 24" fill="currentColor"><path d="M13.4 2.2 4.6 13.5c-.3.4 0 .9.5.9h5.3l-1.1 7.1c-.1.6.7.9 1 .4l8.9-11.4c.3-.4 0-.9-.5-.9h-5.3l1.1-6.9c.1-.6-.7-.9-1.1-.5Z"/></svg>"##;

const ICON_MEDAL: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="9" r="5.7"/><circle cx="12" cy="9" r="2.2"/><path d="m8.8 13.8-1.4 7 4.6-2.4 4.6 2.4-1.4-7"/></svg>"##;

const ICON_IMAGE: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4.2" width="18" height="15.6" rx="3"/><circle cx="8.4" cy="9.3" r="1.5"/><path d="m21 15.2-4.6-4.6L5.3 21.7"/></svg>"##;

const ICON_MOVES: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6.2h11"/><path d="M9 12h11"/><path d="M9 17.8h11"/><circle cx="4.2" cy="6.2" r="1.2" fill="currentColor" stroke="none"/><circle cx="4.2" cy="12" r="1.2" fill="currentColor" stroke="none"/><circle cx="4.2" cy="17.8" r="1.2" fill="currentColor" stroke="none"/></svg>"##;

const ICON_FIRST: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M6.2 5.5v13"/><path d="m18 6-8 6 8 6Z" fill="currentColor" stroke="none"/></svg>"##;

const ICON_PREV: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="m14.5 6-6 6 6 6"/></svg>"##;

const ICON_NEXT: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="m9.5 6 6 6-6 6"/></svg>"##;

const ICON_LAST: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.8 5.5v13"/><path d="m6 6 8 6-8 6Z" fill="currentColor" stroke="none"/></svg>"##;

const ICON_USER: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="8.3" r="4"/><path d="M4.6 20.2c.6-4 3.5-6.2 7.4-6.2s6.8 2.2 7.4 6.2"/></svg>"##;

const ICON_LOCK: &str = r##"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="10.2" width="14" height="10" rx="2.6"/><path d="M8 10.2V7.5a4 4 0 0 1 8 0v2.7"/></svg>"##;

/// Renders a named inline interface icon by key.
///
/// Unknown keys fall back to the move-list glyph so a typo never leaves an
/// empty control. Icons are decorative and hidden from assistive technology.
#[component]
pub fn Icon(
    /// Key of the inline icon to render.
    name: &'static str,
) -> impl IntoView {
    let markup = match name {
        "learn" => ICON_LEARN,
        "play" => ICON_PLAY,
        "review" => ICON_REVIEW,
        "flame" => ICON_FLAME,
        "bolt" => ICON_BOLT,
        "medal" => ICON_MEDAL,
        "image" => ICON_IMAGE,
        "moves" => ICON_MOVES,
        "first" => ICON_FIRST,
        "prev" => ICON_PREV,
        "next" => ICON_NEXT,
        "last" => ICON_LAST,
        "user" => ICON_USER,
        "lock" => ICON_LOCK,
        _ => ICON_MOVES,
    };

    view! { <span class="icon" aria-hidden="true" inner_html=markup></span> }
}
